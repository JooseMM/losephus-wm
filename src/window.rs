use core::fmt;
use std::fmt::Display;

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM},
        Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute},
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        UI::{
            Shell::{IVirtualDesktopManager, VirtualDesktopManager},
            WindowsAndMessaging::{
                GW_OWNER, GWL_STYLE, GetClassNameW, GetWindow, GetWindowLongPtrW,
                GetWindowTextLengthW, GetWindowTextW, IsIconic, IsWindowVisible, IsZoomed,
                SW_SHOWNORMAL, ShowWindow, WINDOW_STYLE, WS_CHILD,
            },
        },
    },
    core::{BOOL, GUID},
};

#[derive(Clone, Debug, Copy)]
pub struct TrackableWindow {
    handler: HWND,
}

#[derive(Clone, Debug, Copy)]
pub struct HidingWindow {
    handler: HWND,
}

#[derive(Clone, Debug, Copy)]
pub struct DestroyedWindow {
    handler: HWND,
}

pub trait Window {
    fn handler(&self) -> HWND;
}

pub trait Untrackable {
    fn handler(&self) -> HWND;
}

pub enum WindowFailure {
    UnusableWindowHandler(String),
    SystemParentIDLookupFailure(String),
    ScreenDimensionTrackingFailure,
    ClassNameNotFound,
}

impl fmt::Display for WindowFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WindowFailure::UnusableWindowHandler(msg) => {
                write!(f, "invalid window handler state: {msg}.")
            }
            WindowFailure::SystemParentIDLookupFailure(e) => {
                write!(f, "failed to locate it's desktop parent COM: {e}.")
            }
            WindowFailure::ScreenDimensionTrackingFailure => {
                write!(f, "failed to determine the current screen dimensions.")
            }
            WindowFailure::ClassNameNotFound => {
                write!(f, "classname not found.")
            }
        }
    }
}

impl DestroyedWindow {
    pub fn new(hwnd: HWND) -> Result<Self, WindowFailure> {
        unsafe {
            let default_err = Err(WindowFailure::UnusableWindowHandler(
                "not closing handler".into(),
            ));

            /* should be minimize */
            if IsIconic(hwnd).as_bool() {
                return default_err;
            }

            /* is window hidden (on another virtual desktop, etc.)*/
            let mut cloaked: u32 = 0;
            let cloaked_res = DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                std::ptr::from_mut(&mut cloaked).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            if cloaked_res.is_ok() && cloaked != 0 {
                return default_err;
            }

            /* if there is a window parent skip (This is a child window) */
            if GetWindow(hwnd, GW_OWNER).is_ok() {
                return default_err;
            }

            if IsWindowVisible(hwnd).as_bool() {
                return default_err;
            }

            if GetWindowTextLengthW(hwnd) == 0 {
                return default_err;
            }

            let style = WINDOW_STYLE(GetWindowLongPtrW(hwnd, GWL_STYLE) as u32);
            if style.contains(WS_CHILD) {
                return default_err;
            }

            if should_exclude_by_classname(hwnd) {
                return default_err;
            }

            Ok(Self { handler: hwnd })
        }
    }
}

impl HidingWindow {
    pub fn new(hwnd: HWND) -> Result<Self, WindowFailure> {
        unsafe {
            let default_err = Err(WindowFailure::UnusableWindowHandler(
                "not closing handler".into(),
            ));

            /* should be minimize */
            if !IsIconic(hwnd).as_bool() {
                dbg!("is minimize");
                return default_err;
            }

            /* is window hidden (on another virtual desktop, etc.)*/
            let mut cloaked: u32 = 0;
            let cloaked_res = DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                std::ptr::from_mut(&mut cloaked).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            if cloaked_res.is_ok() && cloaked != 0 {
                dbg!("is clocked");
                return default_err;
            }

            /* if there is a window parent skip (This is a child window) */
            if GetWindow(hwnd, GW_OWNER).is_ok() {
                dbg!("has parent");
                return default_err;
            }

            if !IsWindowVisible(hwnd).as_bool() {
                dbg!("is invisible");
                return default_err;
            }

            if GetWindowTextLengthW(hwnd) == 0 {
                dbg!("has zero text");
                return default_err;
            }

            let style = WINDOW_STYLE(GetWindowLongPtrW(hwnd, GWL_STYLE) as u32);
            if style.contains(WS_CHILD) {
                dbg!("contains style child");
                return default_err;
            }

            if should_exclude_by_classname(hwnd) {
                return default_err;
            }

            Ok(Self { handler: hwnd })
        }
    }
}

impl TrackableWindow {
    pub fn new(
        hwnd: HWND,
        desktop_manager: &IVirtualDesktopManager,
    ) -> Result<Self, WindowFailure> {
        /* Skip not usable windows */
        let default_err = Err(WindowFailure::UnusableWindowHandler(
            "unusable handler".into(),
        ));
        // println!("{title}", title = get_window_title(hwnd));
        unsafe {
            /* is minimize */
            if IsIconic(hwnd).as_bool() {
                // dbg!("is_iconic");
                return default_err;
            }

            /* if there is a window parent skip (This is a child window) */
            if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
                if !owner.is_invalid() {
                    // dbg!("parent");
                    return default_err;
                }
            }

            if !IsWindowVisible(hwnd).as_bool() {
                // dbg!("invisible");
                return default_err;
            }

            if GetWindowTextLengthW(hwnd) == 0 {
                // dbg!("text 0");
                return default_err;
            }

            let style = WINDOW_STYLE(GetWindowLongPtrW(hwnd, GWL_STYLE) as u32);
            if style.contains(WS_CHILD) {
                // dbg!("style child");
                return default_err;
            }

            if should_exclude_by_classname(hwnd) {
                // dbg!("excluded");
                return default_err;
            }

            /* A cloaked window is still "visible" to Windows but not drawn on screen.
             * Cloaked on the current desktop = hidden ghost window, reject it.
             * Cloaked on another virtual desktop = real window, keep tracking it. */
            let mut cloaked: u32 = 0;
            let cloaked_res = DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                std::ptr::from_mut(&mut cloaked).cast(),
                std::mem::size_of::<u32>() as u32,
            );
            if cloaked_res.is_ok() && cloaked != 0 {
                let on_current = desktop_manager
                    .IsWindowOnCurrentVirtualDesktop(hwnd)
                    .map(|b| b.as_bool())
                    .unwrap_or(true);

                if on_current {
                    // dbg!("cloacked");
                    return default_err;
                }
            }
        }

        Ok(Self { handler: hwnd })
    }

    pub fn handler(&self) -> HWND {
        self.handler
    }

    pub fn get_system_desktop_parent_id(
        &self,
        virtual_desktop_manager: &IVirtualDesktopManager,
    ) -> Result<GUID, WindowFailure> {
        unsafe {
            virtual_desktop_manager
                .GetWindowDesktopId(self.handler)
                .map_err(|e| WindowFailure::SystemParentIDLookupFailure(e.to_string()))
        }
    }

    pub extern "system" fn enum_window_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let desktop_manager: IVirtualDesktopManager =
                match CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER) {
                    Ok(dm) => dm,
                    Err(_) => return true.into(),
                };

            if let Ok(w) = TrackableWindow::new(hwnd, &desktop_manager) {
                let windows = &mut *(lparam.0 as *mut Vec<TrackableWindow>);
                windows.push(w);
            }
        }
        true.into()
    }

    pub fn unzoomed_if_needed(&self) {
        unsafe {
            if IsZoomed(self.handler).into() {
                let _ = ShowWindow(self.handler, SW_SHOWNORMAL);
            }
        }
    }
}

impl Window for TrackableWindow {
    fn handler(&self) -> HWND {
        self.handler
    }
}

impl Untrackable for HidingWindow {
    fn handler(&self) -> HWND {
        self.handler
    }
}

impl Untrackable for DestroyedWindow {
    fn handler(&self) -> HWND {
        self.handler
    }
}

impl Display for TrackableWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "title: {title} | classname: {classname}",
            title = get_window_title(self.handler),
            classname = get_classname(self.handler)
        )
    }
}

impl Display for HidingWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "title: {title} | classname: {classname}",
            title = get_window_title(self.handler),
            classname = get_classname(self.handler)
        )
    }
}

fn get_classname(hwnd: HWND) -> String {
    unsafe {
        let mut buf = [0u16; 256];
        let len = GetClassNameW(hwnd, &mut buf);
        if len <= 0 {
            return String::new();
        }

        String::from_utf16_lossy(&buf[..len as usize])
    }
}

fn get_window_title(hwnd: HWND) -> String {
    unsafe {
        let handler = hwnd;
        let len = GetWindowTextLengthW(handler);
        if len <= 0 {
            return String::new();
        }

        /* +1 for the trailing null terminator required by `GetWindowTextW` */
        let mut buf = vec![0u16; (len as usize) + 1];
        let copied = GetWindowTextW(handler, &mut buf);
        if copied <= 0 {
            return String::new();
        }

        return String::from_utf16_lossy(&buf[..copied as usize]);
    }
}

fn should_exclude_by_classname(hwnd: HWND) -> bool {
    let classname = get_classname(hwnd);
    if matches!(
        classname.as_str(),
        "Progman"
            | "WorkerW"
            | "Windows.UI.Core.CoreWindow"
            | "VirtualDesktopHotkeySwitcher"
            | "XamlExplorerHostIslandWindow"
    ) {
        return true;
    }

    false
}
