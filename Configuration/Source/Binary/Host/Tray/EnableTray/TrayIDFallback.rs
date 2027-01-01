//! # LibraryMountain::Binary::Host::Tray::EnableTray::TrayIDFallback: legacy tray id
//!
//! ## Contract
//!
//! - `Const`: legacy lowercase tray id (`tray`) probed when no configured tray
//!   is found.
//!
//! ## Limits
//!
//! - Constant only.

/// Legacy lowercase id probed as a fallback for builds without config tray.
pub(super) const Const: &str = "tray";
