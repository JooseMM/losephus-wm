use std::cell::RefCell;

use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    System::Com::CoUninitialize,
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
        WindowsAndMessaging::{
            DispatchMessageW, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_MINIMIZEEND, GetForegroundWindow, GetMessageW, MSG, PostMessageW,
            PostQuitMessage, TranslateMessage, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
            WM_CLOSE,
        },
    },
};

use crate::{
    core::{AppState, get_window_title, skip_window},
    events::{
        HotkeyEvents::{self, WmActionQuit},
        register_hotkeys,
    },
};

pub mod core;
pub mod events;

thread_local! {
    static APP_STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

pub fn set_thread_window(state: AppState) {
    APP_STATE.with(|cell| {
        *cell.borrow_mut() = Some(state);
    });
}

fn clear_thread_state() {
    let _ = APP_STATE.try_with(|cell| {
        if let Ok(mut borrow) = cell.try_borrow_mut() {
            *borrow = None;
        }
    });
}

fn main() {
    let state = match AppState::initialize() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("ERROR: {err}", err = e.to_string());
            unsafe {
                CoUninitialize();
            }
            return;
        }
    };

    set_thread_window(state);

    if let Err(e) = register_hotkeys() {
        return exit(Some(&e.to_string()));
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
        exit(Some("ERROR: failure setting event hook."));
        return;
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
            if msg.wParam.0 as i32 == HotkeyEvents::WmActionQuit as i32 {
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

    exit(None);
}

fn exit(e: Option<&str>) {
    if let Some(err) = e {
        eprintln!("ERROR: {err}");
    }

    clear_thread_state();
    unsafe {
        CoUninitialize();
    }
}

pub unsafe extern "system" fn win_event_proc(
    _h_win_event_hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _dw_event_thread: u32,
    _dwms_event_time: u32,
) {
    // APP_STATE.with(|cell| {
    //     if let Some(state) = cell.borrow_mut().as_mut() {
    //         println!("{}", state.desktops().len());
    //     }
    // });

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
