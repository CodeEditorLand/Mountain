//! # LibraryMountain::Binary::Initialize::CLIParse::IsWorkspaceFile: workspace-file predicate
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> bool`: true when the path exists as a regular file and its
//!   extension is `.code-workspace` (ASCII case-insensitive).
//!
//! ## Limits
//!
//! - Touches the filesystem (`is_file`); a directory named `*.code-workspace`
//!   or a missing path is not a workspace file.

/// Whether `Path` is an existing `.code-workspace` file.
pub fn Fn(Path:&Path) -> bool {

	Path.is_file()

		&& Path
			.extension()
			.and_then(|Extension| Extension.to_str())
			.is_some_and(|Extension| {
				Extension.eq_ignore_ascii_case("code-workspace")
			})
}

use std::path::Path;
