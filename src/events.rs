use core::fmt;

use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        Input::KeyboardAndMouse::{MOD_ALT, MOD_SHIFT, RegisterHotKey, UnregisterHotKey},
        WindowsAndMessaging::{
            DispatchMessageW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_SHOW,
            EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART,
            GetForegroundWindow, GetMessageW, MSG, PostMessageW, PostQuitMessage, TranslateMessage,
            WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_CLOSE,
        },
    },
};

use crate::{
    core::{with_desktop_context, with_desktop_context_mut},
    window::{DestroyedWindow, HidingWindow, TrackableWindow},
};

#[repr(i32)]
pub enum HotkeyEvents {
    WmActionOrganize = 1,
    WmActionQuit,
    WmActionKillWindow,
    WmActionOpenTerminal,

    WmActionMoveToTop,

    WmActionDebug,

    WmActionFocusDesktop1,
    WmActionFocusDesktop2,
    WmActionFocusDesktop3,
    WmActionFocusDesktop4,
    WmActionFocusDesktop5,
}

#[derive(Debug)]
pub enum HotkeysEventFailure {
    RegisteringFailure(String),
    UnregisteringFailure(String),
}

impl fmt::Display for HotkeysEventFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RegisteringFailure(e) => write!(f, "failed to register hotkey: {e}"),
            Self::UnregisteringFailure(e) => {
                write!(f, "failed to register hotkey: {e}")
            }
        }
    }
}

pub fn unregister_hotkeys() -> Result<(), HotkeysEventFailure> {
    unsafe {
        UnregisterHotKey(None, HotkeyEvents::WmActionOrganize as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionKillWindow as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionQuit as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionFocusDesktop1 as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionFocusDesktop2 as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionFocusDesktop3 as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionFocusDesktop4 as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionFocusDesktop5 as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionMoveToTop as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;

        UnregisterHotKey(None, HotkeyEvents::WmActionDebug as i32)
            .map_err(|e| HotkeysEventFailure::UnregisteringFailure(e.to_string()))?;
    }
    Ok(())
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

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionQuit as i32,
            MOD_ALT | MOD_SHIFT,
            0x51, /* Q */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionFocusDesktop1 as i32,
            MOD_ALT,
            0x31, /* 1 */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionFocusDesktop2 as i32,
            MOD_ALT,
            0x32, /* 2 */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionFocusDesktop3 as i32,
            MOD_ALT,
            0x33, /* 3 */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionFocusDesktop4 as i32,
            MOD_ALT,
            0x34, /* 4 */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionFocusDesktop5 as i32,
            MOD_ALT,
            0x35, /* 5 */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionMoveToTop as i32,
            MOD_ALT,
            0x46, /* F */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;

        RegisterHotKey(
            None,
            HotkeyEvents::WmActionDebug as i32,
            MOD_ALT,
            0x44, /* D */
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
            let id = msg.wParam.0 as i32;

            if id == HotkeyEvents::WmActionKillWindow as i32 {
                let current = GetForegroundWindow();
                if let Err(e) = PostMessageW(Some(current), WM_CLOSE, WPARAM(0), LPARAM(0)) {
                    eprintln!(
                        "ERROR: unable to close the desire window {err}",
                        err = e.to_string()
                    );
                }
                continue;
            }

            if id == HotkeyEvents::WmActionQuit as i32 {
                PostQuitMessage(0);
                continue;
            }

            if id == HotkeyEvents::WmActionOrganize as i32 {
                with_desktop_context(|ctx| {
                    if let Err(e) = ctx.apply_fibonacci_layout() {
                        eprintln!("ERROR: {e}");
                    }
                });
                continue;
            }

            if id == HotkeyEvents::WmActionFocusDesktop1 as i32 {
                with_desktop_context(|ctx| match ctx.focus_desktop(0) {
                    Ok(_) => (),
                    Err(e) => eprintln!("ERROR: {e}"),
                });
                continue;
            }

            if id == HotkeyEvents::WmActionFocusDesktop2 as i32 {
                with_desktop_context(|ctx| match ctx.focus_desktop(1) {
                    Ok(_) => (),
                    Err(e) => eprintln!("ERROR: {e}"),
                });
                continue;
            }

            if id == HotkeyEvents::WmActionFocusDesktop3 as i32 {
                with_desktop_context(|ctx| match ctx.focus_desktop(2) {
                    Ok(_) => (),
                    Err(e) => eprintln!("ERROR: {e}"),
                });
                continue;
            }

            if id == HotkeyEvents::WmActionFocusDesktop4 as i32 {
                with_desktop_context(|ctx| match ctx.focus_desktop(3) {
                    Ok(_) => (),
                    Err(e) => eprintln!("ERROR: {e}"),
                });
                continue;
            }

            if id == HotkeyEvents::WmActionFocusDesktop5 as i32 {
                with_desktop_context(|ctx| match ctx.focus_desktop(4) {
                    Ok(_) => (),
                    Err(e) => eprintln!("ERROR: {e}"),
                });
                continue;
            }

            if id == HotkeyEvents::WmActionMoveToTop as i32 {
                with_desktop_context_mut(|ctx| {
                    if let Err(e) = ctx.move_to_top() {
                        eprintln!("ERROR: {e}");
                        return;
                    }

                    if let Err(e) = ctx.apply_fibonacci_layout() {
                        eprintln!("ERROR: {e}");
                    }
                });
                continue;
            }

            if id == HotkeyEvents::WmActionDebug as i32 {
                with_desktop_context_mut(|ctx| {
                    dbg!(ctx);
                });
                continue;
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
            with_desktop_context_mut(|state| {
                if let Ok(window) = TrackableWindow::new(hwnd, state.desktop_manager()) {
                    match state.track_window(window) {
                        Ok(_) => (),
                        Err(e) => return eprintln!("ERROR: {err}", err = e.to_string()),
                    }
                }
            });
        }

        EVENT_OBJECT_DESTROY => {
            if let Ok(closing) = DestroyedWindow::new(hwnd) {
                with_desktop_context_mut(|state| match state.untrack_window(&closing) {
                    Ok(_) => (),
                    Err(e) => return eprintln!("ERROR: {err}", err = e.to_string()),
                });
            }
        }

        EVENT_SYSTEM_MINIMIZESTART => {
            if let Ok(closing) = HidingWindow::new(hwnd) {
                with_desktop_context_mut(|state| match state.untrack_window(&closing) {
                    Ok(_) => (),
                    Err(e) => return eprintln!("ERROR: {err}", err = e.to_string()),
                });
            }
        }

        EVENT_SYSTEM_FOREGROUND => {
            with_desktop_context_mut(|state| {
                if let Ok(w) = TrackableWindow::new(hwnd, state.desktop_manager()) {
                    match state.sync_window_desktop() {
                        Ok(_) => (),
                        Err(e) => eprint!("ERROR: {e}"),
                    }

                    match state.update_focus(w) {
                        Ok(_) => (),
                        Err(e) => eprint!("ERROR: {e}"),
                    };

                }
            });
        }
        _ => (),
    };
}
