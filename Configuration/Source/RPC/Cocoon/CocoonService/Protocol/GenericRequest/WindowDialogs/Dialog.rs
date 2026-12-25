//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::WindowDialogs::Dialog: dialog handlers
//!
//! ## Contract
//!
//! - Declares the five dialog-domain handler modules: `ShowInputBox`,
//!   `ShowMessage`, `ShowMessageRequest`, `ShowOpenDialog` and
//!   `ShowSaveDialog`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own their handlers.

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
