//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl: source-control and debug channel index
//!
//! ## Contract
//!
//! - `MUST` declare the local Git wire handlers (`Git`), the debug command
//!   router (`Debug`) and the diagnostic wire handlers (`Diagnostic`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each handler.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Debug;

/// `diagnostic:getBootMarks` - webview performance-mark round-trip.
pub mod Diagnostic;

pub mod Git;
