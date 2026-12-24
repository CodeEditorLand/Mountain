//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::WindowDialogs::Surface: surface handlers
//!
//! ## Contract
//!
//! - Declares the five window-surface handler modules: `CreateStatusBarItem`,
//!   `SetStatusBarText`, `CreateWebviewPanel`, `SetWebviewHTML` and
//!   `OpenExternal`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their handlers.

/// Creates a status bar item.
pub mod CreateStatusBarItem;

/// Updates a status bar item's text.
pub mod SetStatusBarText;

/// Creates a webview panel.
pub mod CreateWebviewPanel;

/// Replaces a webview panel's HTML.
pub mod SetWebviewHTML;

/// Hands a URL to the system handler.
pub mod OpenExternal;
