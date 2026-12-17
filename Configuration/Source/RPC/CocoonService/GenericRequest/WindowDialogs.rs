//! # Mountain::RPC::CocoonService::GenericRequest::WindowDialogs
//!
//! ## What this is
//!
//! Generic-request window and dialog handlers; it declares `ApplyEdit`,
//! `CreateStatusBarItem`, `CreateWebviewPanel`, `OpenDocument`, `OpenExternal`,
//! `SaveAll`, `SetStatusBarText`, `SetWebviewHTML`, `ShowInputBox`,
//! `ShowMessage`, `ShowOpenDialog`, `ShowSaveDialog` and `ShowTextDocument`
//! and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   handlers.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ApplyEdit;

pub mod CreateStatusBarItem;

pub mod CreateWebviewPanel;

pub mod OpenDocument;

pub mod OpenExternal;

pub mod SaveAll;

pub mod SetStatusBarText;

pub mod SetWebviewHTML;

pub mod ShowInputBox;

pub mod ShowMessage;

pub mod ShowOpenDialog;

pub mod ShowSaveDialog;

pub mod ShowTextDocument;
