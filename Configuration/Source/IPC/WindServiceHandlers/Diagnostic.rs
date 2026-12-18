//! # Mountain::IPC::WindServiceHandlers::Diagnostic
//!
//! ## What this is
//!
//! Diagnostic wire handlers that need their own module: `BootMarks` (the
//! webview performance-mark round-trip behind `diagnostic:getBootMarks`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `BootMarks` owns the
//!   refusal rules.

/// Webview performance-mark round-trip for `diagnostic:getBootMarks`.
pub mod BootMarks;
