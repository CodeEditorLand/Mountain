//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::HostProbe: host probes
//!
//! ## Contract
//!
//! - `Window_Count(ApplicationHandle) -> Result<Value, String>`: returns the
//!   number of Tauri webview windows, floored at `1`.
//! - `Is_Always_On_Top() -> Result<Value, String>`: returns the shared
//!   `AlwaysOnTop` flag.
//! - `Toggle_Always_On_Top(ApplicationHandle) -> Result<Value, String>`: flips
//!   `AlwaysOnTop`, applies the new value to the `main` window with
//!   `set_always_on_top`, and returns it.
//! - `Thermal_State() -> Result<Value, String>`: on macOS parses `pmset -g
//!   therm` `CPU_Speed_Limit` (`100` -> `"nominal"`, `90..=99` -> `"fair"`,
//!   otherwise `"serious"`); other hosts return `"nominal"`.
//! - `Is_Admin() -> Result<Value, String>`: on Unix returns whether `id -u`
//!   prints `0`; other hosts return `false`.
//! - `MUST` return the safe default (`1`, `"nominal"`, `false`) when a platform
//!   command fails or is absent (mechanism: `unwrap_or` and `match` arms).
//! - Refuses a missing `main` window when toggling when ... the flag still
//!   flips and is returned; only the window call is skipped (mechanism: `match`
//!   arm and ignored `Result`).
//! - `MUST NOT` return `Err`: every function answers `Ok`.
//!
//! ## Limits
//!
//! - `AlwaysOnTop` is process-local and not reconciled with the real window
//!   state.
//! - Thermal values outside `90..=100` map to `"serious"`.
//! - `Is_Admin` checks only the Unix effective UID, not Windows elevation.
//! - A failed platform command is indistinguishable from a negative answer.
//!
//! Cohesive mechanism: `AlwaysOnTop` is shared by `Toggle_Always_On_Top` and
//! `Is_Always_On_Top`; the remaining probes are independent nativeHost atoms
//! grouped in this file.

#[path = "HostProbe/AlwaysOnTop.rs"]
pub mod AlwaysOnTop;

#[path = "HostProbe/Window_Count.rs"]
pub mod Window_Count;

#[path = "HostProbe/Is_Always_On_Top.rs"]
pub mod Is_Always_On_Top;

#[path = "HostProbe/Toggle_Always_On_Top.rs"]
pub mod Toggle_Always_On_Top;

#[path = "HostProbe/Thermal_State.rs"]
pub mod Thermal_State;

#[path = "HostProbe/Is_Admin.rs"]
pub mod Is_Admin;
