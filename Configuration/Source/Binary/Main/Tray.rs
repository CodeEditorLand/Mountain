//! # LibraryMountain::Binary::Main::Tray: tray command index shim
//!
//! ## Contract
//!
//! - Declares no children and holds no definitions.
//! - `MUST NOT` own tray handlers: the tray surface lives under `Binary/Tray/`
//!   (`EnableTray`, `SwitchTrayIcon`).
//!
//! ## Limits
//!
//! - Nothing at this level: organizational shim; `Binary::Host::Tray` owns the tray
//!   surface.
