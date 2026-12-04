use core::fmt;
use std::{
    cell::RefCell,
    fmt::{Display, Formatter},
    thread::sleep,
    time::Duration,
};

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        Graphics::{
            Dwm::{DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
            Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
        },
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW},
        },
        UI::{
            HiDpi::GetDpiForWindow,
            Shell::{IVirtualDesktopManager, VirtualDesktopManager},
            WindowsAndMessaging::{
                EnumWindows, GetForegroundWindow, GetWindowRect, SWP_NOZORDER, SWP_SHOWWINDOW,
                SetForegroundWindow, SetWindowPos,
            },
        },
    },
    core::{GUID, w},
};

use crate::{
    events::unregister_hotkeys,
    window::{TrackableWindow, Untrackable},
};

thread_local! {
    static DESKTOP_STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

pub enum DesktopFailure {
    COMInitializationFailure,
    DesktopManagerInitializationFailure(String),
    TrackingWindowsFailure(String),
    ScreenDimensionTrackingFailure,
    WindowManipulationFailure(String),
    DesktopNotFound,
    NoDesktopAvailable,
    FocusingWindowFailure(String),
}

impl Display for DesktopFailure {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::DesktopManagerInitializationFailure(msg) => {
                write!(f, "failed to initialize desktop manager: {msg}")
            }
            Self::TrackingWindowsFailure(msg) => {
                write!(f, "failed while tracking windows: {msg}")
            }
            Self::ScreenDimensionTrackingFailure => {
                write!(f, "failed to retrieve screen dimensions")
            }
            Self::WindowManipulationFailure(msg) => {
                write!(f, "window manipulation failed: {msg}")
            }
            Self::DesktopNotFound => {
                write!(f, "desktop not found.")
            }
            Self::NoDesktopAvailable => {
                write!(f, "no desktop are available right now.")
            }
            Self::COMInitializationFailure => {
                write!(f, "COM Initialization failure.")
            }
            Self::FocusingWindowFailure(msg) => {
                write!(f, "failure trying to focus a window: {msg}")
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct State {
    desktop_manager: IVirtualDesktopManager,
    focus_window_index: Option<usize>,
    focus_desktop_index: Option<usize>,
    desktops: Vec<(GUID, Vec<TrackableWindow>)>,
    dimensions: Option<Dimensions>,
}

#[derive(Clone, Debug)]
pub struct Dimensions {
    width: i32,
    height: i32,
    gap: f32,
}

impl Dimensions {
    pub fn new(width: i32, height: i32, gap: f32) -> Self {
        Self { width, height, gap }
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn gap(&self) -> f32 {
        self.gap
    }
}

impl State {
    pub fn initialize() -> Result<(), DesktopFailure> {
        let mut windows: Vec<TrackableWindow> = vec![];
        let mut focus_desktop_index: Option<usize> = None;
        let mut focus_window_index: Option<usize> = None;
        let mut dimensions: Option<Dimensions> = None;
        let mut desktops = virtual_desktop_order()?
            .into_iter()
            .map(|id| (id, Vec::new()))
            .collect::<Vec<(GUID, Vec<TrackableWindow>)>>();

        unsafe {
            let res = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            if res.is_err() {
                eprintln!("Failed to initialize COM");
                return Err(DesktopFailure::COMInitializationFailure);
            }

            let desktop_manager: IVirtualDesktopManager =
                CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER).map_err(
                    |e| DesktopFailure::DesktopManagerInitializationFailure(e.to_string()),
                )?;

            EnumWindows(
                Some(TrackableWindow::enum_window_callback),
                LPARAM(&mut windows as *mut Vec<TrackableWindow> as isize),
            )
            .map_err(|e| DesktopFailure::TrackingWindowsFailure(e.to_string()))?;

            let focus_hwnd = GetForegroundWindow();

            for (index, window) in windows.iter().enumerate() {
                let id = desktop_manager
                    .GetWindowDesktopId(window.handler())
                    .map_err(|_| DesktopFailure::DesktopNotFound)?;

                if let None = dimensions {
                    dimensions = windows
                        .first()
                        .map(|w| extract_dimensions(w.handler()))
                        .transpose()?;
                }

                let parent_index = desktops
                    .iter()
                    .position(|(_id, _)| id == *_id)
                    .ok_or_else(|| DesktopFailure::DesktopNotFound)?;

                desktops
                    .get_mut(parent_index)
                    .ok_or_else(|| DesktopFailure::DesktopNotFound)
                    .map(|(_, w)| w)?
                    .push(*window);

                if let None = focus_window_index
                    && !focus_hwnd.is_invalid()
                    && focus_hwnd == window.handler()
                {
                    focus_desktop_index = Some(parent_index);
                    focus_window_index = Some(index);
                }
            }

            let state = Self {
                desktop_manager,
                focus_window_index: None,
                focus_desktop_index,
                desktops,
                dimensions,
            };

            Ok(set_thread_state(state))
        }
    }

    pub fn desktop_manager(&self) -> &IVirtualDesktopManager {
        &self.desktop_manager
    }

    pub fn dimensions(&self) -> Option<&Dimensions> {
        self.dimensions.as_ref()
    }

    pub fn apply_fibonacci_layout(&self) -> Result<(), DesktopFailure> {
        if self.desktops.is_empty() {
            return Err(DesktopFailure::WindowManipulationFailure(
                "no desktops found.".into(),
            ));
        }

        let dimensions = self.dimensions.as_ref().ok_or_else(|| {
            DesktopFailure::WindowManipulationFailure("No dimensions found".into())
        })?;

        const GOLDEN_RATIO: f32 = 1.618_f32;

        let gap = dimensions.gap();
        let screen_w = dimensions.width();
        let screen_h = dimensions.height();

        let mut rx: f32 = gap;
        let mut ry: f32 = gap;
        let mut rw: f32 = (screen_w as f32) - (gap * 2.0_f32);
        let mut rh: f32 = (screen_h as f32) - (gap * 2.0_f32);

        let desktop_index = self
            .focus_desktop_index
            .ok_or_else(|| DesktopFailure::DesktopNotFound)?;
        let windows = self
            .desktops
            .get(desktop_index)
            .map(|(_, windows)| windows)
            .ok_or_else(|| DesktopFailure::DesktopNotFound)?;

        for (index, window) in windows.iter().enumerate() {
            window.unzoomed_if_needed();
            let target = window.handler();

            let win_x = rx;
            let win_y = ry;
            let mut win_w = rw;
            let mut win_h = rh;

            let has_next = index + 1 < windows.len();
            if has_next {
                if index % 2 == 0 {
                    // Vertical split: cut width by the golden ratio
                    win_w = rw / GOLDEN_RATIO;

                    // Next origin starts where this window ends
                    rx += win_w;
                    rw -= win_w;

                    win_w -= gap;
                } else {
                    // Horizontal split: cut height by the golden ratio
                    win_h = rh / GOLDEN_RATIO;

                    // Next origin starts where this window ends
                    ry += win_h;
                    rh -= win_h;

                    win_h -= gap;
                }
            }

            // Apply DWM invisible border compensation so flush windows align cleanly
            let mut real_rect = RECT::default();
            let mut visual_rect = RECT::default();

            let got_real = unsafe { GetWindowRect(target, &mut real_rect) }.is_ok();
            let got_visual = got_real
                && unsafe {
                    DwmGetWindowAttribute(
                        target,
                        DWMWA_EXTENDED_FRAME_BOUNDS,
                        std::ptr::from_mut(&mut visual_rect).cast(),
                        std::mem::size_of::<RECT>() as u32,
                    )
                }
                .is_ok();

            unsafe {
                if got_visual {
                    let left_padding = visual_rect.left - real_rect.left;
                    let right_padding = real_rect.right - visual_rect.right;
                    let bottom_padding = real_rect.bottom - visual_rect.bottom;

                    let final_x = (win_x as i32) - left_padding;
                    let final_y = win_y as i32;
                    let final_w = (win_w as i32) + left_padding + right_padding;
                    let final_h = (win_h as i32) + bottom_padding;

                    let _ = SetWindowPos(
                        target,
                        None,
                        final_x,
                        final_y,
                        final_w,
                        final_h,
                        SWP_SHOWWINDOW | SWP_NOZORDER,
                    );
                } else {
                    let _ = SetWindowPos(
                        target,
                        None,
                        win_x as i32,
                        win_y as i32,
                        win_w as i32,
                        win_h as i32,
                        SWP_SHOWWINDOW | SWP_NOZORDER,
                    );
                }
            }
        }

        Ok(())
    }

    pub fn untrack_window(&mut self, closing: &dyn Untrackable) -> Result<(), DesktopFailure> {
        for (_, windows) in self.desktops.iter_mut() {
            windows.retain_mut(|w| w.handler() != closing.handler());
        }
        Ok(())
    }

    pub fn track_window(&mut self, window: TrackableWindow) -> Result<(), DesktopFailure> {
        let desktop_id = self.get_desktop_id(window.handler())?;

        match self
            .desktops
            .iter_mut()
            .enumerate()
            .find(|(_, (_desktop_id, _))| *_desktop_id == desktop_id)
            .map(|(index, (_, windows))| (index, windows))
        {
            Some((index, windows)) => {
                self.focus_desktop_index = Some(index);
                windows.push(window);
                self.focus_window_index = Some(windows.iter().count().saturating_sub(1));
                Ok(())
            }
            None => {
                self.desktops.push((desktop_id, vec![window]));
                self.focus_desktop_index = Some(self.desktops.iter().count().saturating_sub(1));
                self.focus_desktop_index = Some(0);
                Ok(())
            }
        }
    }

    pub fn update_focus(&mut self, target: TrackableWindow) -> Result<(), DesktopFailure> {
        let current_desktop = self.get_desktop_id(target.handler())?;

        match self
            .desktops
            .iter()
            .enumerate()
            .position(|(_, (d_id, _))| *d_id == current_desktop)
        {
            Some(desktop_index) => {
                for (index, (_, windows)) in self.desktops.iter_mut().enumerate() {
                    if index == desktop_index {
                        match windows.iter().position(|w| w.handler() == target.handler()) {
                            Some(idx) => {
                                self.focus_window_index = Some(idx);
                            }
                            None => {
                                windows.push(target);
                                self.focus_window_index = Some(0);
                            }
                        }

                        self.focus_desktop_index = Some(index);
                        continue;
                    }

                    windows.retain_mut(|w| w.handler() != target.handler());
                }
            }
            None => {
                for (_, w) in self.desktops.iter_mut() {
                    w.retain_mut(|w| w.handler() != target.handler());
                }
                self.desktops.push((current_desktop, vec![target]));
                self.focus_desktop_index = Some(self.desktops.iter().count());
                self.focus_window_index = Some(0);
            }
        };

        Ok(())
    }

    pub fn move_to_top(&mut self) -> Result<(), DesktopFailure> {
        let focus_desktop_index = self
            .focus_desktop_index
            .ok_or_else(|| DesktopFailure::DesktopNotFound)?;
        let focus_window_index = self.focus_window_index.ok_or_else(|| {
            DesktopFailure::WindowManipulationFailure("handler not being tracked".into())
        })?;

        let windows = self
            .desktops
            .get_mut(focus_desktop_index)
            .map(|(_, w)| w)
            .ok_or_else(|| DesktopFailure::DesktopNotFound)?;

        let window = windows.remove(focus_window_index);
        windows.insert(0, window);

        Ok(())
    }

    fn get_desktop_id(&self, handler: HWND) -> Result<GUID, DesktopFailure> {
        for _ in 0..3 {
            if let Ok(id) = unsafe { self.desktop_manager.GetWindowDesktopId(handler) } {
                return Ok(id);
            }
            sleep(Duration::from_millis(20));
        }
        Err(DesktopFailure::DesktopNotFound)
    }

    pub fn focus_desktop(&self, index: usize) -> Result<(), DesktopFailure> {
        for (i, (_, windows)) in self.desktops.iter().enumerate() {
            if i == index {
                if windows.is_empty() {
                    return Err(DesktopFailure::FocusingWindowFailure(
                        "desktop has no tracked windows".into(),
                    ));
                }
                if let Some(w) = windows.first() {
                    let handler = w.handler();
                    unsafe {
                        if !SetForegroundWindow(handler).as_bool() {
                            return Err(DesktopFailure::FocusingWindowFailure("unexpected".into()));
                        }
                    }
                }
                return Ok(());
            }
        }

        Err(DesktopFailure::FocusingWindowFailure(
            "desktop has no tracked windows".into(),
        ))
    }
}

impl Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut display = String::new();

        for (desktop_id, windows) in &self.desktops {
            display.push_str(&format!("Desktop ID: {:?}\n", desktop_id));
            for window in windows {
                display.push_str(&format!("\t- {window}\n"));
            }
        }
        write!(f, "{display}")
    }
}

pub fn with_desktop_context<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&State) -> R,
{
    DESKTOP_STATE
        .try_with(|cell| {
            let borrow = cell.try_borrow().ok()?;
            let state = borrow.as_ref()?;
            Some(f(state))
        })
        .ok()
        .flatten()
}

pub fn with_desktop_context_mut<F, R>(f: F) -> Option<R>
where
    F: FnOnce(&mut State) -> R,
{
    DESKTOP_STATE
        .try_with(|cell| {
            let mut borrow = cell.try_borrow_mut().ok()?;
            let state = borrow.as_mut()?;
            Some(f(state))
        })
        .ok()
        .flatten()
}

pub fn set_thread_state(state: State) {
    DESKTOP_STATE.with(|cell| {
        *cell.borrow_mut() = Some(state);
    });
}

pub fn clear_thread_state() {
    let _ = DESKTOP_STATE.try_with(|cell| {
        if let Ok(mut borrow) = cell.try_borrow_mut() {
            *borrow = None;
        }
    });
}

pub fn exit(e: Option<&str>) {
    if let Some(err) = e {
        eprintln!("ERROR: {err}");
    }

    clear_thread_state();

    if let Err(e) = unregister_hotkeys() {
        println!("ERROR: {err}", err = e.to_string())
    }

    unsafe {
        CoUninitialize();
    }
}

fn extract_dimensions(handler: HWND) -> Result<Dimensions, DesktopFailure> {
    let mut monitor_info = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };

    unsafe {
        let h_monitor = MonitorFromWindow(handler, MONITOR_DEFAULTTONEAREST);
        if !GetMonitorInfoW(h_monitor, &mut monitor_info).as_bool() {
            return Err(DesktopFailure::ScreenDimensionTrackingFailure);
        }

        // `rcWork` gives screen coordinates minus the taskbar.
        let work_area = monitor_info.rcWork;
        let dpi = GetDpiForWindow(handler);
        let scale_factor = (dpi as f32) / 96.0_f32;

        return Ok(Dimensions::new(
            work_area.right - work_area.left,
            work_area.bottom - work_area.top,
            10.0_f32 * scale_factor,
        ));
    }
}

fn virtual_desktop_order() -> Result<Vec<GUID>, DesktopFailure> {
    let key = w!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops");
    let value = w!("VirtualDesktopIDs");

    unsafe {
        let mut size = 0u32;
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            value,
            RRF_RT_REG_BINARY,
            None,
            None,
            Some(&mut size),
        )
        .ok()
        .map_err(|_| DesktopFailure::DesktopNotFound)?;

        let mut buf = vec![0u8; size as usize];
        RegGetValueW(
            HKEY_CURRENT_USER,
            key,
            value,
            RRF_RT_REG_BINARY,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut size),
        )
        .ok()
        .map_err(|_| DesktopFailure::DesktopNotFound)?;

        Ok(buf
            .chunks_exact(16)
            .map(|b| {
                GUID::from_values(
                    u32::from_le_bytes(b[0..4].try_into().unwrap()),
                    u16::from_le_bytes(b[4..6].try_into().unwrap()),
                    u16::from_le_bytes(b[6..8].try_into().unwrap()),
                    b[8..16].try_into().unwrap(),
                )
            })
            .filter(|id| *id != GUID::zeroed())
            .collect())
    }
}
