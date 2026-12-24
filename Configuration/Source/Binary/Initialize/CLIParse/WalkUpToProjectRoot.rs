//! # LibraryMountain::Binary::Initialize::CLIParse::WalkUpToProjectRoot: project-root walk-up
//!
//! ## Contract
//!
//! - `Fn(<Start>) -> PathBuf`: walks up from `Start` looking for a project-root
//!   marker (`Cargo.toml`, `package.json`, `.git`, `pyproject.toml`, `go.mod`,
//!   `pnpm-workspace.yaml`, `deno.json`, `deno.jsonc`) and returns the first
//!   ancestor that owns one, or `Start` itself when nothing matches.
//!
//! ## Limits
//!
//! - First marker wins; stops at the filesystem root.

/// Walk up from `Start` looking for a project-root marker (`Cargo.toml`,
/// `package.json`, `.git`, `pyproject.toml`, `go.mod`, `pnpm-workspace.yaml`,
/// `deno.json`, `deno.jsonc`). Returns the first ancestor that owns one, or
/// `Start` itself when nothing matches before the filesystem root.
///
/// Why: when a developer launches the binary from a `Target/debug/` build
/// directory, `current_dir()` is the build folder, which has no source files.
/// Walking up to the nearest project root gives extensions a workspace folder
/// they can actually scan.
pub(super) fn Fn(Start:&Path) -> PathBuf {
	const Markers:&[&str] = &[
		"Cargo.toml",
		"package.json",
		".git",
		"pyproject.toml",
		"go.mod",
		"pnpm-workspace.yaml",
		"deno.json",
		"deno.jsonc",
	];

	let mut Cursor:&Path = Start;

	loop {
		for Marker in Markers {
			if Cursor.join(Marker).exists() {
				return Cursor.to_path_buf();
			}
		}

		match Cursor.parent() {
			Some(Parent) if Parent != Cursor => Cursor = Parent,

			_ => break,
		}
	}

	Start.to_path_buf()
}

use std::path::Path;
use std::path::PathBuf;
