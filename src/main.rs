use windows::Win32::System::Com::CoUninitialize;

use crate::{
    core::{State, exit},
    events::initialize_event_listening,
};

pub mod core;
pub mod events;
pub mod window;

fn main() {
    match State::initialize() {
        Ok(_) => (),
        Err(e) => {
            eprintln!("ERROR: {err}", err = e.to_string());
            unsafe {
                CoUninitialize();
            }
            return;
        }
    };

    let listening_err = initialize_event_listening();
    exit(listening_err.map(|err| err.to_string()).as_deref());
}
