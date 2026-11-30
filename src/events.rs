use core::fmt;

use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        Input::KeyboardAndMouse::{MOD_ALT, RegisterHotKey},
        WindowsAndMessaging::{
            DispatchMessageW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_MINIMIZEEND, GetForegroundWindow, GetMessageW, MSG, PostMessageW,
            TranslateMessage, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_CLOSE,
        },
    },
};

use crate::core::{get_window_title, skip_window};
#[repr(i32)]
pub enum HotkeyEvents {
    WmActionOrganize = 1,
    WmActionQuit,
    WmActionKillWindow,
    WmActionOpenTerminal,
    WmActionResetState,

    WmActionMoveUp,
    WmActionMoveDown,
    WmActionMoveRight,
    WmActionMoveLeft,

    WmActionFocusDesktop1,
    WmActionFocusDesktop2,
    WmActionFocusDesktop3,
    WmActionFocusDesktop4,
    WmActionFocusDesktop5,
    WmActionFocusDesktop6,
    WmActionFocusDesktop7,
    WmActionFocusDesktop8,
    WmActionFocusDesktop9,
}

#[derive(Debug)]
pub enum HotkeysEventFailure {
    RegisteringFailure(String),
}

#[derive(Debug)]
pub enum GeneralEventFailure {}

impl fmt::Display for GeneralEventFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            _ => write!(f, ""),
        }
    }
}

impl fmt::Display for HotkeysEventFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RegisteringFailure(e) => write!(f, "failed to register hotkey: {e}"),
        }
    }
}

pub fn register_hotkeys() -> Result<(), HotkeysEventFailure> {
    unsafe {
        RegisterHotKey(
            None,
            HotkeyEvents::WmActionOrganize as i32,
            MOD_ALT,
            0x54, /* T */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionKillWindow as i32,
            MOD_ALT,
            0x51, /* Q */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;
    }

    Ok(())
}

pub fn initialize_event_listening() -> Option<String> {
    if let Err(e) = register_hotkeys() {
        return Some(e.to_string());
    }

    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_OBJECT_CLOAKED,
            None,
            Some(win_event_proc),
            0,
            0,
            WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
        )
    };
    if hook.is_invalid() {
        return Some("ERROR: failure setting event hook.".into());
    }

    unsafe {
        let mut msg = MSG {
            hwnd: HWND::default(),
            message: 0,
            wParam: WPARAM(0),
            lParam: LPARAM(0),
            time: 0,
            pt: Default::default(),
        };

        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if msg.wParam.0 as i32 == HotkeyEvents::WmActionKillWindow as i32 {
                let current = GetForegroundWindow();
                if let Err(e) = PostMessageW(Some(current), WM_CLOSE, WPARAM(0), LPARAM(0)) {
                    eprintln!(
                        "ERROR: unable to close the desire window {err}",
                        err = e.to_string()
                    );
                }
            }

            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = UnhookWinEvent(hook);
    }

    None
}

unsafe extern "system" fn win_event_proc(
    _h_win_event_hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _dw_event_thread: u32,
    _dwms_event_time: u32,
) {
    match event {
        EVENT_OBJECT_SHOW | EVENT_SYSTEM_MINIMIZEEND => {
            if !skip_window(hwnd) {
                let title = get_window_title(hwnd);
                println!("Title: {title}");
            }
        }
        _ => (),
    };
}
