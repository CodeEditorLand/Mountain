//! # LibraryMountain::ProcessManagement::CocoonManagement::Launch::ResolveBootstrapScript: locate the Cocoon entry
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle: &AppHandle) -> Result<PathBuf,
//!   Error_Common::Enum>`: returns the first existing candidate among the Tauri
//!   resource path, executable-relative dev paths and cwd-relative paths for
//!   `Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js`.
//! - Refuses a missing entry with `FileSystemNotFound` naming the tried paths
//!   and the build command (mechanism: `ok_or_else`).
//!
//! ## Limits
//!
//! - Does not verify the found file is readable or a valid Node script.
//! - Candidate order is resource, executable-relative, then cwd-relative; the
//!   first hit wins.
//! - Does not resolve symlinks or canonicalize paths.

/// Resolves the compiled Cocoon sidecar entry script path.
///
/// # Errors
///
/// Returns `FileSystemNotFound` when none of the candidate paths exist.
pub(crate) fn Fn(
	ApplicationHandle:&AppHandle,
) -> Result<PathBuf, Error_Common::Enum> {

	let path_resolver:PathResolver<Wry> = ApplicationHandle.path().clone();

	let mut Candidates:Vec<PathBuf> = Vec::new();

	// 1) Tauri bundled resource:
	//    Resources/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js
	if let Ok(P) = path_resolver.resolve(
		super::super::Contract::CocoonBundleProbe::Const
			.trim_start_matches("../"),

		BaseDirectory::Resource,
	) {
		Candidates.push(P);
	}

	drop(path_resolver);

	// 2) Dev tree relative to the executable:
	//    Element/Mountain/Target/<profile>/<bin> ->
	//    Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js
	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Candidates.push(Dir.join(
				"../../../Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.\
				 js",
			));

			Candidates.push(Dir.join(
				"../Resources/Cocoon/Target/Bootstrap/Implementation/Cocoon/\
				 Main.js",
			));
		}
	}

	// 3) Cwd-relative (Land root or Mountain root).
	if let Ok(Cwd) = std::env::current_dir() {
		Candidates.push(Cwd.join(
			"Element/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js",
		));

		Candidates.push(
			Cwd.join(
				"../Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js",
			),
		);

		Candidates.push(
			Cwd.join("Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js"),
		);
	}

	let ScriptPath =
		Candidates.iter().find(|P| P.exists()).cloned().ok_or_else(|| {
			Error_Common::Enum::FileSystemNotFound(
				format!(
					"Cocoon sidecar entry not found. Tried: {}. Run `pnpm run \
					 prepublishOnly --filter=@codeeditorland/cocoon` (or \
					 `Maintain Build --Profile debug-electron`) before \
					 launching.",
					Candidates
						.iter()
						.map(|P| P.display().to_string())
						.collect::<Vec<_>>()
						.join(", ")
				)
				.into(),
			)
		})?;

	// Tauri's resource resolver returns an extended-length `\\?\D:\...`
	// path on Windows. Node 22's CommonJS entry resolver treats that as the
	// drive root and crashes with `EISDIR: lstat 'D:'` before the sidecar
	// can bind its port.
	let ScriptPath = super::BuildCocoonEnvironment::NativePath(ScriptPath);

	dev_log!(
		"cocoon",

		"[CocoonManagement] Found sidecar entry at: {}",

		ScriptPath.display()
	);

	Ok(ScriptPath)
}

use std::path::PathBuf;

use Common::Error::Common as Error_Common;

use tauri::{
	AppHandle,
	Manager,
	Wry,
	path::{BaseDirectory, PathResolver},
};

use crate::dev_log;
