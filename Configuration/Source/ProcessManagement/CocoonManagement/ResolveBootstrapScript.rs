//! # Mountain::ProcessManagement::CocoonManagement::ResolveBootstrapScript
//!
//! ## What this is
//!
//! Resolves the compiled Cocoon sidecar entry
//! (`Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js`) directly: Tauri
//! resources first, then the dev tree relative to the executable or cwd. The
//! bundle is the one entry Mountain spawns; there is no separate loader script.
//!
//! ## What it refuses
//!
//! - Entry not found: `FileSystemNotFound` naming the probe paths and the build
//!   command to run.

use std::path::PathBuf;

use ::Common::Error::Common;
use tauri::{
	AppHandle,
	Manager,
	Wry,
	path::{BaseDirectory, PathResolver},
};

use crate::dev_log;

pub(crate) fn Fn(
	ApplicationHandle:&AppHandle,
) -> Result<PathBuf, Common::Enum> {
	let path_resolver:PathResolver<Wry> = ApplicationHandle.path().clone();

	let mut Candidates:Vec<PathBuf> = Vec::new();

	// 1) Tauri bundled resource:
	//    Resources/Cocoon/Target/Bootstrap/Implementation/Cocoon/Main.js
	if let Ok(P) = path_resolver.resolve(
		super::CocoonBundleProbe.trim_start_matches("../"),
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
			Common::Enum::FileSystemNotFound(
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

	dev_log!(
		"cocoon",
		"[CocoonManagement] Found sidecar entry at: {}",
		ScriptPath.display()
	);

	Ok(ScriptPath)
}
