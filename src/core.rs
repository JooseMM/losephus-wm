use core::fmt;
use std::collections::HashMap;

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM},
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        },
        UI::{
            Shell::{IVirtualDesktopManager, VirtualDesktopManager},
            WindowsAndMessaging::{
                EnumWindows, GW_OWNER, GWL_STYLE, GetClassNameW, GetWindow, GetWindowLongPtrW,
                GetWindowTextLengthW, GetWindowTextW, IsWindowVisible, WINDOW_STYLE, WS_CHILD,
            },
        },
    },
    core::{BOOL, GUID},
};

#[derive(Debug)]
pub enum InitializationFailure {
    COMInitializationFailure,
    VirtualDesktopManagerInitializationFailure(String),
    TrackingWindowsFailure(String),
    WindowsDimensionTrackingFailure(String),
}

impl fmt::Display for InitializationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::COMInitializationFailure => write!(f, "failed to initialize COM"),
            Self::VirtualDesktopManagerInitializationFailure(msg) => {
                write!(f, "failed to initialize VirtualDesktopManager: {msg}")
            }
            Self::TrackingWindowsFailure(msg) => write!(f, "failed to track windows: {msg}"),
            Self::WindowsDimensionTrackingFailure(msg) => {
                write!(f, "failed to track window dimensions: {msg}")
            }
        }
    }
}

pub struct AppState {
    _desktop_manager: IVirtualDesktopManager,
    desktops: HashMap<GUID, Vec<HWND>>,
}

impl AppState {
    pub fn initialize() -> Result<Self, InitializationFailure> {
        Self::initialize_com()?;
        let _desktop_manager = Self::initialize_virtual_desktop_manager()?;
        let desktops = Self::initialize_desktops(&_desktop_manager)?;

        Ok(Self {
            _desktop_manager,
            desktops,
        })
    }

    pub fn desktops(&self) -> &HashMap<GUID, Vec<HWND>> {
        &self.desktops
    }

    fn initialize_virtual_desktop_manager() -> Result<IVirtualDesktopManager, InitializationFailure>
    {
        unsafe {
            match CoCreateInstance(&VirtualDesktopManager, None, CLSCTX_INPROC_SERVER) {
                Ok(dm) => Ok(dm),
                Err(e) => {
                    return Err(
                        InitializationFailure::VirtualDesktopManagerInitializationFailure(
                            e.to_string(),
                        ),
                    );
                }
            }
        }
    }

    fn initialize_com() -> Result<(), InitializationFailure> {
        unsafe {
            let res = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            if res.is_err() {
                eprintln!("Failed to initialize COM");
                return Err(InitializationFailure::COMInitializationFailure);
            }

            Ok(())
        }
    }

    fn initialize_desktops(
        virtual_desktop_manager: &IVirtualDesktopManager,
    ) -> Result<HashMap<GUID, Vec<HWND>>, InitializationFailure> {
        let mut windows: Vec<HWND> = vec![];
        unsafe {
            match EnumWindows(
                Some(Self::enum_window_callback),
                LPARAM(&mut windows as *mut Vec<HWND> as isize),
            ) {
                Ok(_) => {
                    let mut desktop: HashMap<GUID, Vec<HWND>> = HashMap::new();
                    for w in windows {
                        match virtual_desktop_manager.GetWindowDesktopId(w) {
                            Ok(id) => {
                                if desktop.contains_key(&id) {
                                    let list = desktop.get_mut(&id).unwrap();
                                    list.push(w);
                                    continue;
                                }

                                desktop.insert(id, vec![w]);
                            }
                            Err(e) => eprintln!("Desktop not found: {e}"),
                        }
                    }
                    Ok(desktop)
                }
                Err(e) => Err(InitializationFailure::TrackingWindowsFailure(e.to_string())),
            }
        }
    }

    extern "system" fn enum_window_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            /* Skip not usable windows */
            if skip_window(hwnd) {
                return true.into();
            }

            let windows = &mut *(lparam.0 as *mut Vec<HWND>);
            windows.push(hwnd);
        }
        true.into()
    }
}

pub fn skip_window(hwnd: HWND) -> bool {
    unsafe {
        /* if there is a window parent skip (This is a child window) */
        if GetWindow(hwnd, GW_OWNER).is_ok() {
            return true;
        }

        if !IsWindowVisible(hwnd).as_bool() {
            return true;
        }

        if GetWindowTextLengthW(hwnd) == 0 {
            return true;
        }

        let style = WINDOW_STYLE(GetWindowLongPtrW(hwnd, GWL_STYLE) as u32);
        if style.contains(WS_CHILD) {
            return true;
        }

        if matches!(
            get_class_name(hwnd).as_str(),
            "Progman" | "WorkerW" | "Windows.UI.Core.CoreWindow"
        ) {
            return true;
        }
    }

    false
}

fn get_class_name(hwnd: HWND) -> String {
    unsafe {
        let mut buf = [0u16; 256];
        let len = GetClassNameW(hwnd, &mut buf);
        if len <= 0 {
            return String::new();
        }
        return String::from_utf16_lossy(&buf[..len as usize]);
    }
}

pub fn get_window_title(hwnd: HWND) -> String {
    unsafe {
        let len = GetWindowTextLengthW(hwnd);
        if len <= 0 {
            return String::new();
        }

        /* +1 for the trailing null terminator required by `GetWindowTextW` */
        let mut buf = vec![0u16; (len as usize) + 1];
        let copied = GetWindowTextW(hwnd, &mut buf);
        if copied <= 0 {
            return String::new();
        }

        return String::from_utf16_lossy(&buf[..copied as usize]);
    }
}

