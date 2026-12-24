//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::StatusBar: status-bar handlers
//!
//! ## Contract
//!
//! - Declares the two status-bar handler modules: `CreateStatusBarItem` and
//!   `SetStatusBarText`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.

/// CreateStatusBarItem handler: creates a status-bar item for an extension.
pub mod CreateStatusBarItem;

/// SetStatusBarText handler: updates the text of a status-bar item.
pub mod SetStatusBarText;
