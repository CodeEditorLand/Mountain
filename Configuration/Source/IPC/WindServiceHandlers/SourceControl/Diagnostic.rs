//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Diagnostic: diagnostic wire handlers
//!
//! ## Contract
//!
//! - `MUST` declare `BootMarks`, the webview performance-mark round-trip behind
//!   `diagnostic:getBootMarks`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `BootMarks` owns the refusal
//!   rules.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Webview performance-mark round-trip for `diagnostic:getBootMarks`.
pub mod BootMarks;
