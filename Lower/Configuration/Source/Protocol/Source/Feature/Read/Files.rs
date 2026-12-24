//! # Protocol::Source::Feature::Read::Files: collect the Rust files under one directory.

use std::path::Path;

/// Collect the Rust files under one directory (shared `Hosted::Walk`).
pub fn Fn(Directory:&Path) -> Vec<std::path::PathBuf> {
	Hosted::Walk::Files::Fn(Directory, Some("rs"))
}
