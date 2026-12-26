//! # LibraryMountain::RPC::Cocoon::CocoonService::GenericRequest::WindowDialogs: window and dialog handlers
//!
//! ## Contract
//!
//! - Declares three category routers over one module per window or dialog
//!   request: `Document` (`ApplyEdit`, `OpenDocument`, `SaveAll`,
//!   `ShowTextDocument`), `Dialog` (`ShowInputBox`, `ShowMessage`,
//!   `ShowMessageRequest`, `ShowOpenDialog`, `ShowSaveDialog`) and `Surface`
//!   (`CreateStatusBarItem`, `SetStatusBarText`, `CreateWebviewPanel`,
//!   `SetWebviewHTML`, `OpenExternal`).
//! - Re-exports each category so `WindowDialogs::<Name>` keeps naming every
//!   handler module directly.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the category routers declare the
//!   children and the children own their handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Document edit, open, save and show handlers.
pub mod Document;

/// Message, input and file-dialog handlers.
pub mod Dialog;

/// Status-bar, webview and external-open surface handlers.
pub mod Surface;

pub use Document::*;

pub use Dialog::*;

pub use Surface::*;
