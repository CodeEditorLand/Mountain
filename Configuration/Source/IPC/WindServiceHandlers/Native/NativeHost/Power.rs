//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power: power-save handler index
//!
//! ## Contract
//!
//! - `MUST` declare the power-save handlers: `PowerSaveBlocker` (the
//!   `caffeinate` children and the battery probe) and `StartPowerSaveBlocker`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Power-save blockers (`caffeinate` children) and the battery probe.
pub mod PowerSaveBlocker;

pub mod StartPowerSaveBlocker;
