//! # LibraryMountain::RPC::Cocoon::CocoonService::Terminal: terminal handlers
//!
//! ## Contract
//!
//! - Declares the live `ResizeTerminal` handler module: the `terminal.resize`
//!   notification reaches it through `GenericNotification::TerminalResize`.
//! - `MUST` expose the handler only through its child module (mechanism: `pub
//!   mod` declaration).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ResizeTerminal` owns the live
//!   resize handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.
/// ResizeTerminal handler: resizes an open terminal.
pub mod ResizeTerminal;
