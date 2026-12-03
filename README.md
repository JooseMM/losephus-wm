# losephus-wm

Rust-based tiling window manager for Windows, using the Windows API and COM virtual desktop interfaces.

## Features

- Golden-ratio/Fibonacci window tiling
- Windows 10/11 virtual desktop tracking
- Global hotkeys
- Window show, hide, destroy, minimize, and focus tracking
- DPI-aware monitor dimensions
- DWM border compensation
- Automatic exclusion of shell and system windows
- Per-desktop window state

## Hotkeys

| Shortcut | Action |
|---|---|
| `Alt+T` | Apply Fibonacci layout |
| `Alt+Q` | Close the foreground window |
| `Alt+Shift+Q` | Exit losephus-wm |
| `Alt+F` | Move the focused window to the top and reapply layout |
| `Alt+1` through `Alt+5` | Focus virtual desktop 1 through 5 |

## Layout

The layout engine alternates between vertical and horizontal subdivisions.

- Window bounds are calculated using the golden ratio (`1.618`)
- A 10-pixel DPI-scaled gap is applied around windows
- Maximized windows are restored before repositioning
- DWM extended frame bounds compensate for invisible window borders
- The layout is restricted to the work area, excluding the taskbar

## Implementation

### Dependencies

- Rust edition 2024
- `windows` crate `0.62`

Windows API feature areas:

- COM
- Registry
- Shell and virtual desktops
- Windows and Direct Manipulation messaging
- Keyboard and mouse input
- Accessibility event hooks
- GDI
- DPI awareness
- Desktop Window Manager

### Structure

- `src/main.rs` — application initialization and shutdown
- `src/core.rs` — desktop state, virtual desktop discovery, layout, and window management
- `src/events.rs` — hotkey registration and WinEvent event loop
- `src/window.rs` — window filtering and Win32 window metadata

### Window Detection

A window is tracked only if it:

- Is visible
- Is not minimized
- Has a title
- Is not a child window
- Does not use a recognized shell/system class name
- Is not cloaked on any virtual desktop

Excluded class names include `Progman`, `WorkerW`, and Windows shell/core host classes.

### Desktop State

Virtual desktop IDs are read from:

```text
HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\VirtualDesktops
```

The window-to-desktop mapping is maintained through `IVirtualDesktopManager` and Windows COM APIs.

## Requirements

- Windows
- Rust toolchain supporting Rust edition 2024
- Windows SDK libraries supported by the `windows` crate
- COM support

## Build

```powershell
cargo build
```

Run the produced executable:

```powershell
cargo run
```

## Release Build

```powershell
cargo build --release
```

The release executable is generated under:

```text
target/release/losephus-wm.exe
```
