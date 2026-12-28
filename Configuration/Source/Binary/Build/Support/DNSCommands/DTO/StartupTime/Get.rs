//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO::StartupTime::Get: read the bind instant
//!
//! ## Contract
//!
//! - `Fn() -> String`: returns the stored bind instant, or `"unknown"` when the
//!   cell is unset.
//! - `MUST NOT` panic when the cell is unset (mechanism: `Option` fallback).
//!
//! ## Limits
//!
//! - Does not distinguish an unset cell from a stored literal `"unknown"`.
//! - No error channel; the caller receives only the string.

/// Returns the stored bind instant or `"unknown"` before initialization.
pub(crate) fn Fn() -> String {

	Const.get().cloned().unwrap_or_else(|| "unknown".to_string())
}

use super::Const::Const;
