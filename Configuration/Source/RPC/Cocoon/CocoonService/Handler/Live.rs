//! # LibraryMountain::RPC::Cocoon::CocoonService::Handler::Live: live typed handlers
//!
//! ## Contract
//!
//! - Declares the two live typed handler modules: `Initialization` (the
//!   `cancel_operation` RPC) and `Terminal` (`ResizeTerminal` is live through
//!   `GenericNotification::TerminalResize`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.

/// Extension-host cancellation handler; `CancelOperation` is live.
pub mod Initialization;

/// Terminal handlers; `ResizeTerminal` is live.
pub mod Terminal;
