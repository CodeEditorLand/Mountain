//! # LibraryMountain::Boundary::Scan::Rust_Files: Rust file collection

/// Collects every `*.rs` under `Dir`, sorted.
#[cfg(feature = "Surface_Generated")]
pub(in crate::Boundary) fn Fn(Dir:&Path, Out:&mut Vec<PathBuf>) {
	Common::Boundary::Files::Rust_Files::Fn(Dir, Out);
}

use std::path::{Path, PathBuf};
