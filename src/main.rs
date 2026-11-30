use std::cell::RefCell;

use windows::Win32::System::Com::CoUninitialize;

use crate::{core::AppState, events::initialize_event_listening};

pub mod core;
pub mod events;

thread_local! {
    static APP_STATE: RefCell<Option<AppState>> = const { RefCell::new(None) };
}

pub fn set_thread_state(state: AppState) {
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

    set_thread_state(state);

    let listening_err = initialize_event_listening();
    exit(listening_err.map(|err| err.to_string()).as_deref());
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
