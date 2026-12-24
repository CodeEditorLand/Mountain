//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Webview: webview handlers
//!
//! ## Contract
//!
//! - Declares the five webview-domain handler modules: `CreateWebviewPanel`,
//!   `DisposeWebviewPanel`, `OnDidReceiveMessage`, `PostWebviewMessage` and
//!   `SetWebviewHTML`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.

/// CreateWebviewPanel handler: creates a new webview panel.
pub mod CreateWebviewPanel;

/// DisposeWebviewPanel handler: disposes an existing webview panel.
pub mod DisposeWebviewPanel;

/// OnDidReceiveMessage handler: processes a message received from a webview.
pub mod OnDidReceiveMessage;

/// PostWebviewMessage handler: posts a message to a webview panel.
pub mod PostWebviewMessage;

/// SetWebviewHTML handler: sets the HTML content of a webview panel.
pub mod SetWebviewHTML;
