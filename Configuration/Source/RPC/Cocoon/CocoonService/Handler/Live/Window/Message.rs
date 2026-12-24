//! # LibraryMountain::RPC::Cocoon::CocoonService::Window::Message: message handlers
//!
//! ## Contract
//!
//! - Declares the four message-domain handler modules: `ShowErrorMessage`,
//!   `ShowInformationMessage`, `ShowWarningMessage` and `OpenExternal`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.

/// ShowErrorMessage handler: displays an error message dialog to the user.
pub mod ShowErrorMessage;

/// ShowInformationMessage handler: displays an informational message dialog.
pub mod ShowInformationMessage;

/// ShowWarningMessage handler: displays a warning message dialog to the user.
pub mod ShowWarningMessage;

/// OpenExternal handler: opens a URI in an external application.
pub mod OpenExternal;
