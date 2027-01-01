//! # LibraryMountain::Boundary::Scan::Rust_Files: Rust file collection

/// Collects every `*.rs` under `Directory`, sorted.
#[cfg(feature = "Surface_Generated")]
pub(in crate::Boundary) fn Fn(Directory: &Path, Out: &mut Vec<PathBuf>) {
	Common::Boundary::Files::Rust_Files::Fn(Directory, Out);
}

use std::path::{Path, PathBuf};
