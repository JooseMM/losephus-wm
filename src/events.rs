use core::fmt;

use windows::Win32::UI::Input::KeyboardAndMouse::{MOD_ALT, RegisterHotKey};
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
            HotkeyEvents::WmActionQuit as i32,
            MOD_ALT,
            0x51, /* Q */
        )
        .map_err(|e| {
            return HotkeysEventFailure::RegisteringFailure(e.to_string());
        })?;
    }

    Ok(())
}
