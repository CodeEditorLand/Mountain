//! # LibraryMountain::RPC::Cocoon::CocoonService::Handler: typed handler families
//!
//! ## Contract
//!
//! - Declares the `Live` handler category and re-exports it so
//!   `CocoonService::<Handler>` keeps naming every live handler module
//!   directly.
//! - Only `Live::Initialization::CancelOperation` (the `cancel_operation` RPC)
//!   and `Live::Terminal::ResizeTerminal` (called through
//!   `Protocol::GenericNotification::TerminalResize`) have live callers.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the category owns the handlers.

/// Live typed handler modules.
pub mod Live;

pub use Live::*;
