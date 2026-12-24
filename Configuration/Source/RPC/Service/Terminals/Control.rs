//! # LibraryMountain::RPC::Service::Terminals::Control: terminal handle control
//!
//! ## Contract
//!
//! - Declares the five terminal-handle control modules: `New`, `Attach`,
//!   `IsAttached`, `Missing` and `ImplDefault`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the handle
//!   control methods.

/// Terminal handle constructor.
pub mod New;

/// Binds the real terminal provider.
pub mod Attach;

/// Provider attachment check.
pub mod IsAttached;

/// Missing-provider error.
pub mod Missing;

/// Terminal handle `Default`.
pub mod ImplDefault;
