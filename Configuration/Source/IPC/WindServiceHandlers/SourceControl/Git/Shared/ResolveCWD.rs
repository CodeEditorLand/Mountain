//! # LibraryMountain::IPC::WindServiceHandlers::SourceControl::Git::Shared::ResolveCWD: resolve a working directory
//!
//! ## Contract
//!
//! - `Fn(Raw: &str) -> PathBuf`: returns `PathBuf::from(Raw)` when `<Raw>` is
//!   non-empty, otherwise the current directory.
//! - Refuses nothing: an unreadable current directory falls back to the empty
//!   `PathBuf` (mechanism: `Default` on `Result`).
//!
//! ## Limits
//!
//! - The path is not canonicalized, checked for existence, or expanded (`~` is
//!   not resolved).

/// Converts `<Raw>` to a path, falling back to the current directory.
pub fn Fn(Raw:&str) -> PathBuf {

	if Raw.is_empty() {
		M!(std::env::current_dir() |> Default)
	} else {
		PathBuf::from(Raw)
	}
}

use std::path::PathBuf;
