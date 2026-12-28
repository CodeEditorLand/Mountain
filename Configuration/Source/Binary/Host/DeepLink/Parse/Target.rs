//! # LibraryMountain::Binary::Host::DeepLink::Parse::Target: one external target
//!
//! ## Contract
//!
//! - `Enum`: `Path(PathBuf)` for a file, directory or workspace file, or
//!   `URI(String)` for any `scheme://...` token.
//!
//! ## Limits
//!
//! - Carries the parsed value only; the router decides how to open it.

/// One external target extracted from argv.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Enum {

	/// A filesystem path (file, directory or `.code-workspace`).
	Path(PathBuf),

	/// A URI with a `scheme://` prefix.
	URI(String),
}

use std::path::PathBuf;
