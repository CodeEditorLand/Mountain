//! # Mountain::Binary::Extension::ScanPathConfigure
//!
//! ## What this is
//!
//! Populates extension scan paths: `Ship` override, executable-relative probes
//! (canonical `Static/Application/extensions`, legacy resources, app layout,
//! local `extensions`, monorepo Sky Target, VS Code dependency), user paths
//! (`Lodge` or `~/.fiddee/extensions` plus legacy `~/.land/extensions`),
//! `Extend` (platform-separated) and `Probe` dev paths; `Skip=1|true` omits
//! built-ins and `~/` is expanded.
//!
//! ## What it refuses
//!
//! - A non-existent `Ship` path: warned and ignored; missing optional paths are
//!   skipped.

use std::path::PathBuf;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

/// Configures extension scan paths by resolving paths from the executable
/// directory.
///
/// # Arguments
///
/// * `AppState` - The application state containing ExtensionScanPaths
///
/// # Returns
///
/// A `Result` indicating success or failure.
///
/// # Scan Path Configuration
///
/// This function adds the following default scan paths:
/// - `../Resources/extensions` - Bundled extensions in app resources directory
/// - `extensions` - Local extensions directory relative to executable
///
/// # Errors
///
/// Returns an error if ExtensionScanPaths mutex lock fails.
pub fn ScanPathConfigure(
	AppState:&std::sync::Arc<ApplicationState>,
) -> Result<Vec<PathBuf>, String> {
	dev_log!(
		"extensions",
		"[Extensions] [ScanPaths] Locking ExtensionScanPaths..."
	);

	let mut ScanPathsGuard =
		AppState.Extension.Registry.ExtensionScanPaths.lock();

	// Skip all built-in extensions when either the legacy
	// `Skip` or the `.env.Land.Extensions` flag
	// `Skip` is set. Both accepted so kernel /
	// minimal profiles and the skill-file env stay in sync. User scan path
	// still runs so VSIX-installed extensions remain visible.
	let SkipBuiltins =
		matches!(std::env::var("Skip").as_deref(), Ok("1") | Ok("true"))
			|| matches!(std::env::var("Skip").as_deref(), Ok("1") | Ok("true"));

	if SkipBuiltins {
		dev_log!(
			"extensions",
			"[Extensions] [ScanPaths] Skip=true - skipping all built-in \
			 paths, keeping user path"
		);
	} else {
		dev_log!(
			"extensions",
			"[Extensions] [ScanPaths] Adding default scan paths..."
		);
	}

	// `Ship` takes precedence over the executable-
	// relative probing chain. Useful for CI builds where the bundle layout
	// differs from both the `.app` convention and the repo layout.
	if !SkipBuiltins {
		match std::env::var("Ship") {
			Ok(Override) => {
				let OverridePath = ExpandUserPath(&Override);

				if OverridePath.exists() {
					dev_log!(
						"extensions",
						"[Extensions] [ScanPaths] + {} (Ship)",
						OverridePath.display()
					);

					ScanPathsGuard.push(OverridePath);
				} else {
					dev_log!(
						"extensions",
						"warn: [Extensions] [ScanPaths] Ship={} does not \
						 exist; ignoring",
						Override
					);
				}
			},

			Err(_) => {},
		}
	}

	// Resolve paths from executable directory
	if !SkipBuiltins {
		match std::env::current_exe() {
			Ok(ExecutableDirectory) => {
				match ExecutableDirectory.parent() {
					Some(Parent) => {
						// Resolve `..` segments lexically (no filesystem access
						// needed) so log output is always clean even for
						// non-existent paths. Falls back to
						// `std::fs::canonicalize` for existing paths to also
						// resolve symlinks.
						let Normalize =
							|P:std::path::PathBuf| -> std::path::PathBuf {
								if P.exists() {
									return P.canonicalize().unwrap_or(P);
								}

								let mut Out:Vec<std::path::Component> =
									Vec::new();

								for C in P.components() {
									match C {
										std::path::Component::ParentDir => {
											Out.pop();
										},

										_ => Out.push(C),
									}
								}

								Out.iter().collect()
							};

						// New canonical path:
						// ../Resources/Static/Application/extensions.
						// Extensions land here when tauri.conf.json
						// bundle.resources maps them to
						// "Static/Application/extensions" (single source
						// layout).
						let StaticAppExtPath = Parent
							.join("../Resources/Static/Application/extensions");

						if StaticAppExtPath.exists() {
							let StaticAppExtPath = Normalize(StaticAppExtPath);

							dev_log!(
								"extensions",
								"[Extensions] [ScanPaths] + {} \
								 (Static/Application canonical)",
								StaticAppExtPath.display()
							);

							ScanPathsGuard.push(StaticAppExtPath);
						}

						// Legacy flat path: ../Resources/extensions (kept for
						// backward compat while the tauri.conf.json resources
						// remap takes effect).
						let ResourcesPath =
							Normalize(Parent.join("../Resources/extensions"));

						dev_log!(
							"extensions",
							"[Extensions] [ScanPaths] + {}",
							ResourcesPath.display()
						);

						ScanPathsGuard.push(ResourcesPath);

						// VS Code-style bundle layout:
						// `.app/Contents/Resources/app/extensions`.
						let ResourcesAppPath = Normalize(
							Parent.join("../Resources/app/extensions"),
						);

						dev_log!(
							"extensions",
							"[Extensions] [ScanPaths] + {}",
							ResourcesAppPath.display()
						);

						ScanPathsGuard.push(ResourcesAppPath);

						// Debug/dev path: Target/debug/extensions
						let LocalPath = Parent.join("extensions");

						dev_log!(
							"extensions",
							"[Extensions] [ScanPaths] + {}",
							LocalPath.display()
						);

						ScanPathsGuard.push(LocalPath);

						// Monorepo-layout fallback paths: resolved relative to
						// `Element/Mountain/Target/{debug,release}/`, so they
						// only materialise when the binary runs from inside the
						// repo. Shipped `.app`s launched from `/Applications/`
						// hit the `.exists()` guard and silently skip - no need
						// for a `cfg(debug_assertions)` gate. Keeping these
						// live in release lets a raw `Target/release/<name>`
						// launch find the same 98 built-in extensions a debug
						// build does.
						//
						// Sky Target path: where CopyVSCodeAssets copies
						// built-in extensions during the Sky build.
						let SkyTargetPath = Parent.join(
							"../../../Sky/Target/Static/Application/extensions",
						);

						if SkyTargetPath.exists() {
							let SkyTargetPath = Normalize(SkyTargetPath);

							dev_log!(
								"extensions",
								"[Extensions] [ScanPaths] + {} (Sky Target, \
								 repo-layout)",
								SkyTargetPath.display()
							);

							ScanPathsGuard.push(SkyTargetPath);
						}

						// VS Code dependency path: built-in extensions from the
						// VS Code source checkout - avoids requiring a copy
						// step.
						let DependencyPath = Parent.join(
							"../../../../Dependency/Microsoft/Dependency/\
							 Editor/extensions",
						);

						if DependencyPath.exists() {
							dev_log!(
								"extensions",
								"[Extensions] [ScanPaths] + {} (VS Code \
								 Dependency, repo-layout)",
								DependencyPath.display()
							);

							ScanPathsGuard.push(DependencyPath);
						}
					},

					None => {},
				}
			},

			Err(_) => {},
		}
	} // end !SkipBuiltins

	// User-scope paths: always scanned, independent of whether the binary
	// was launched from the repo, a `.app`, or a symlink on the Desktop.
	// Mirrors VS Code's `~/.vscode-oss/extensions` convention.
	//
	// Atom U1: `Lodge` overrides the default
	// `~/.fiddee/extensions`. Useful for per-workspace sandboxes, shared
	// caches on CI, or running against a test extensions set without
	// polluting the user's real profile. The default root is resolved
	// through the `Utilities::FiddeeRoot` atom so the dotfile name lives
	// in one place.
	match std::env::var("Lodge") {
		Ok(UserOverride) => {
			let OverridePath = ExpandUserPath(&UserOverride);

			dev_log!(
				"extensions",
				"[Extensions] [ScanPaths] + {} (Lodge)",
				OverridePath.display()
			);

			ScanPathsGuard.push(OverridePath);
		},

		Err(_) => {
			let UserExtensionPath =
				crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn()
					.join("extensions");

			dev_log!(
				"extensions",
				"[Extensions] [ScanPaths] + {} (User)",
				UserExtensionPath.display()
			);

			ScanPathsGuard.push(UserExtensionPath);

			// Legacy `.land` extensions directory. Pre-FIDDEE installs landed
			// here, and many users still have extensions installed at
			// `~/.land/extensions` (Roo Code, GitLens, rust-analyzer, etc.).
			// Scan it too when it exists, so the renderer's
			// `extensions:scanUserExtensions` IPC doesn't return 0 entries
			// while assets at those paths get served by the asset cache. The
			// additive scan matches the task-plan T3 recommendation in
			// `NEXT-SESSION-2026-05-26.md`. When `~/.land` is empty or
			// missing, the push is harmless - the scanner skips paths whose
			// directory enumeration yields no manifests.
			match dirs::home_dir() {
				Some(Home) => {
					let LandLegacy = Home.join(".land").join("extensions");

					if LandLegacy.is_dir() {
						dev_log!(
							"extensions",
							"[Extensions] [ScanPaths] + {} (User legacy \
							 ~/.land)",
							LandLegacy.display()
						);

						ScanPathsGuard.push(LandLegacy);
					}
				},

				None => {},
			}
		},
	}

	// Atom U1: additional paths via `Extend`. Mirrors
	// VS Code's `--extensions-dir=<a>:<b>:<c>` CLI. Platform-separator:
	// semicolon on Windows (matches PATHEXT), colon elsewhere.
	match std::env::var("Extend") {
		Ok(Extras) => {
			let Separator = if cfg!(target_os = "windows") { ';' } else { ':' };

			for Candidate in Extras.split(Separator) {
				let Trimmed = Candidate.trim();

				if Trimmed.is_empty() {
					continue;
				}

				let ExtraPath = ExpandUserPath(Trimmed);

				dev_log!(
					"extensions",
					"[Extensions] [ScanPaths] + {} (Extend)",
					ExtraPath.display()
				);

				ScanPathsGuard.push(ExtraPath);
			}
		},

		Err(_) => {},
	}

	// Atom U1: development extensions path - the VS Code equivalent of
	// `--extensionDevelopmentPath=<dir>`. Extensions here always load
	// regardless of enablement state; kept separate from user-scope so a
	// broken dev extension doesn't persist into the user's profile.
	match std::env::var("Probe") {
		Ok(DevExtensions) => {
			let DevPath = ExpandUserPath(&DevExtensions);

			dev_log!(
				"extensions",
				"[Extensions] [ScanPaths] + {} (Probe)",
				DevPath.display()
			);

			ScanPathsGuard.push(DevPath);
		},

		Err(_) => {},
	}

	let ScanPaths = ScanPathsGuard.clone();

	dev_log!(
		"extensions",
		"[Extensions] [ScanPaths] Configured: {:?}",
		ScanPaths
	);

	Ok(ScanPaths)
}

/// Expand a leading `~/` to `$HOME/` for user-provided paths. Environment-var
/// overrides frequently come from operators typing `~/.vscode/extensions`
/// without shell expansion (e.g. in `.env` files, GUI launchers, sidecar
/// manifests). Leaves absolute and relative paths untouched.
fn ExpandUserPath(Raw:&str) -> PathBuf {
	match Raw.strip_prefix("~/") {
		Some(Stripped) => {
			match dirs::home_dir() {
				Some(Home) => {
					return Home.join(Stripped);
				},

				None => {},
			}
		},

		None => {},
	}

	PathBuf::from(Raw)
}
