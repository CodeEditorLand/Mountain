//! # LibraryMountain::ProcessManagement::ServerManagement::Discovery::Candidates: probe order
//!
//! ## Contract
//!
//! - `Fn(ApplicationHandle) -> Vec<PathBuf>`: candidate `serve.js` paths in
//!   probe order (resource, exe-relative, cwd).
//!
//! ## Limits
//!
//! - Returns candidates without checking existence.

/// Candidate `serve.js` paths in probe order (resource, exe-relative, cwd).
pub fn Fn(ApplicationHandle: Option<&AppHandle>) -> Vec<PathBuf> {
	let mut Candidates: Vec<PathBuf> = Vec::new();

	// 1) Tauri bundled resource:
	//    Resources/Server/Target/Microsoft/VSCode/serve.js
	if let Some(ApplicationHandle) = ApplicationHandle {
		if let Ok(Path) = {
			let Eliminated: PathResolver<Wry> =
				ApplicationHandle.path().clone();

			Eliminated
		}
		.resolve(ServerServeProbe::Const, BaseDirectory::Resource)
		{
			Candidates.push(Path);
		}
	}

	// 2) Dev tree relative to the executable:
	//    Element/Mountain/Target/<profile>/<bin> ->
	//    Element/Rest/Target/Microsoft/VSCode/serve.js (test binaries live
	//    under Land/Target/<profile>/deps)
	if let Ok(Exe) = std::env::current_exe() {
		if let Some(Dir) = Exe.parent() {
			Candidates.push(
				Dir.join("../../../Rest/Target/Microsoft/VSCode/serve.js"),
			);

			Candidates.push(Dir.join(
				"../../../../Element/Rest/Target/Microsoft/VSCode/serve.js",
			));

			Candidates.push(
				Dir.join(crate::ResourcePath::Resource_Root)
					.join(crate::ResourcePath::Tauri_Server::Serve_Script),
			);

			// Walk up from the executable (bundle `.app/Contents/MacOS` or
			// `Land/Target/<profile>`) to the monorepo root and probe the
			// Element-relative Rest tree there.
			let mut Ancestor = Some(Dir);

			for _ in 0..10 {
				let Some(At) = Ancestor else {
					break;
				};

				Candidates.push(
					At.join("Element/Rest/Target/Microsoft/VSCode/serve.js"),
				);

				Candidates
					.push(At.join("Rest/Target/Microsoft/VSCode/serve.js"));

				Ancestor = At.parent();
			}
		}
	}

	// 3) CWD-relative (Land root, Element root or Mountain root).
	if let Ok(CWD) = std::env::current_dir() {
		Candidates
			.push(CWD.join("Element/Rest/Target/Microsoft/VSCode/serve.js"));

		Candidates.push(CWD.join("../Rest/Target/Microsoft/VSCode/serve.js"));

		Candidates.push(CWD.join("Rest/Target/Microsoft/VSCode/serve.js"));
	}

	Candidates
}

use std::path::PathBuf;

use tauri::{
	AppHandle,
	Manager,
	Wry,
	path::{BaseDirectory, PathResolver},
};

use super::ServerServeProbe;
