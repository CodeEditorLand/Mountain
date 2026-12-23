//! # LibraryMountain::RPC::CocoonService::GenericRequest::WindowDialogs: window and dialog handlers
//!
//! ## Contract
//!
//! - Declares `ApplyEdit`, `CreateStatusBarItem`, `CreateWebviewPanel`,
//!   `OpenDocument`, `OpenExternal`, `SaveAll`, `SetStatusBarText`,
//!   `SetWebviewHTML`, `ShowInputBox`, `ShowMessage`, `ShowMessageRequest`,
//!   `ShowOpenDialog`, `ShowSaveDialog` and `ShowTextDocument`, one module per
//!   window or dialog request.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own their
//!   handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Applies a list of edits to a document.
pub mod ApplyEdit;

/// Creates a status bar item.
pub mod CreateStatusBarItem;

/// Creates a webview panel.
pub mod CreateWebviewPanel;

/// Opens a document in a view column.
pub mod OpenDocument;

/// Hands a URL to the system handler.
pub mod OpenExternal;

/// Saves every dirty document.
pub mod SaveAll;

/// Updates a status bar item's text.
pub mod SetStatusBarText;

/// Replaces a webview panel's HTML.
pub mod SetWebviewHTML;

/// Shows an input box and returns the entered text.
pub mod ShowInputBox;

/// Shows a message and returns the selected action's numeric handle.
pub mod ShowMessage;

/// Shows a MainThread message with a severity and command handles.
pub mod ShowMessageRequest;

/// Shows an open dialog and returns the chosen URIs.
pub mod ShowOpenDialog;

/// Shows a save dialog and returns the chosen URI.
pub mod ShowSaveDialog;

/// Opens a document and returns success.
pub mod ShowTextDocument;
