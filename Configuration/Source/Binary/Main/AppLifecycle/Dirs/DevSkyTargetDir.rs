//! # LibraryMountain::Binary::Main::AppLifecycle::Dirs::DevSkyTargetDir: dev Sky target directory
//!
//! ## Contract
//!
//! - `Fn() -> Option<PathBuf>`: resolves the Land repo's Element/Sky/Target from
//!   the executable ancestry when LandDevURL is set and non-empty.
//!
//! ## Limits
//!
//! - Returns None outside dev mode or when no ancestor holds the target.

/// Resolves the Land repo's `Element/Sky/Target` from the executable ancestry
/// when `LandDevURL` is set and non-empty. Returns `None` outside dev mode or
/// when no ancestor holds `Element/Sky/Target`.
fn DevSkyTargetDir() -> Option<std::path::PathBuf> {
	if crate::Route::Url::Dev_URL::Fn().is_empty() {
		return None;
	}

	let Exe = std::env::current_exe().ok()?;

	for Ancestor in Exe.ancestors() {
		if Ancestor.join("pnpm-workspace.yaml").exists() {
			let Candidate = Ancestor.join("Element/Sky/Target");

			if Candidate.exists() {
				return Some(Candidate);
			}
		}

		let Candidate = Ancestor.join("Element/Sky/Target");

		if Candidate.exists() {
			return Some(Candidate);
		}
	}

	None
}


