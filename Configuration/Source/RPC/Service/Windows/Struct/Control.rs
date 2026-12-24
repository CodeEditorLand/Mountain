//! # LibraryMountain::RPC::Service::Windows::Struct::Control: window record mutation
//!
//! ## Contract
//!
//! - Declares the seven window-record control modules: `New`, `Upsert`,
//!   `Remove`, `SetTitle`, `SetVisible`, `SetFocused` and `ImplDefault`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each method.

/// Window handle constructor.
pub mod New;

/// Inserts or replaces one window record.
pub mod Upsert;

/// Removes a window record.
pub mod Remove;

/// Sets a window title.
pub mod SetTitle;

/// Sets a window's visibility.
pub mod SetVisible;

/// Sets a window's focus flag.
pub mod SetFocused;

/// Window handle `Default`.
pub mod ImplDefault;
