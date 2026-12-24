//! # LibraryMountain::RPC::Cocoon::CocoonService::Handler::Live: live typed handlers
//!
//! ## Contract
//!
//! - Declares the three live typed handler modules: `Initialization` (the
//!   `cancel_operation` RPC), `Terminal` (`ResizeTerminal` is live through
//!   `GenericNotification::TerminalResize`; the four `AcceptTerminal*` children
//!   are legacy) and `Window` (legacy handlers retained for checked-in tests).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.

/// Extension-host cancellation handler; `CancelOperation` is live.
pub mod Initialization;

/// Terminal handlers; `ResizeTerminal` is live, the four `AcceptTerminal*`
/// children are legacy.
pub mod Terminal;

/// Legacy (unreachable) window, webview, message and progress handlers.
pub mod Window;
