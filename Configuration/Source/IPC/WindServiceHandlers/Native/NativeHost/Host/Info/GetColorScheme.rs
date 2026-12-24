//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Host::Info::GetColorScheme: OS colour scheme probe
//!
//! ## Contract
//!
//! - `Fn::Fn() -> Result<Value, String>`: returns `{ "dark": <bool>,
//!   "highContrast": <bool> }`.
//! - `MUST` compute `dark` once via `DetectDarkMode::Fn` and cache it in
//!   `DarkModeCache::Const` for the process lifetime; `MUST NOT` re-query
//!   `dark` on later calls.
//! - `MUST` probe `highContrast` on every call: Windows registry
//!   `HighContrast\Flags` or GNOME `org.gnome.desktop.a11y.interface
//!   high-contrast`.
//! - Refuses a failed or unsupported probe when ... returns `false` for that
//!   flag (mechanism: `.ok().map(...).unwrap_or(false)` and `#[cfg]` arms).
//!
//! ## Limits
//!
//! - A dark/light switch after the first call is not observed until restart.
//! - `highContrast` is always `false` on macOS (only Windows and Linux probe
//!   it).
//! - Always `Ok`, never `Err`.
//!
//! Implementation detail: `DarkModeCache::Const` and `DetectDarkMode::Fn` are
//! private state and helper used only by `Fn::Fn`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "GetColorScheme/DarkModeCache.rs"]
pub mod DarkModeCache;

#[path = "GetColorScheme/DetectDarkMode.rs"]
pub mod DetectDarkMode;

#[path = "GetColorScheme/Fn.rs"]
pub mod Fn;
