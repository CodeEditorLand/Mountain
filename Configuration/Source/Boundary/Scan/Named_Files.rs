//! # LibraryMountain::Boundary::Scan::Named_Files: named file collection

use std::path::Path;

/// Collects files under `Dir` whose path contains one of `Names`.
#[cfg(feature = "Water_Generated")]
pub(in crate::Boundary) fn Fn(
	Dir:&Path,
	Names:&[&str],
	Out:&mut Vec<String>,
) {
	Common::Boundary::Files::Named_Files::Fn(Dir, Names, Out);
}
