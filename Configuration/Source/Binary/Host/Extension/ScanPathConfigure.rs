//! # LibraryMountain::Binary::Host::Extension::ScanPathConfigure: populate extension scan paths
//!
//! ## Contract
//!
//! - `Fn(AppState) -> Result<Vec<PathBuf>, String>`: appends the resolved scan
//!   paths to `AppState.Extension.Registry.ExtensionScanPaths` and returns a
//!   snapshot of the resulting list.
//! - Appends `Ship` (when it exists), executable-relative probes (bundled
//!   `Static/extensions` then `Static/Application/extensions`, canonical
//!   `Resources/Static/Application/extensions`, `Resources/Static/extensions`,
//!   legacy resources, app layout, local `extensions`, monorepo Sky Target, VS
//!   Code dependency), the user path (`Lodge` or the Fiddee root `extensions`
//!   plus legacy `~/.land/extensions` when it is a directory),
//!   platform-separated `Extend` entries and the `Probe` development path.
//! - `MUST` read the built-in relative paths, the `extensions`/`.land` path
//!   segments and the `Skip`/`Ship`/`Lodge`/`Extend`/`Probe` env keys from
//!   `Common::Probe::ExtensionScan`, never re-type the literals.
//! - `MUST` expand a leading `~/` in `Ship`, `Lodge`, `Extend` and `Probe`
//!   values; `Extend` splits on `;` on Windows and `:` elsewhere and skips
//!   empty segments.
//! - `Skip=1` or `Skip=true` `MUST NOT` add built-in paths; the user, `Extend`
//!   and `Probe` paths still run.
//! - Refuses a non-existent `Ship` path by warning and ignoring it (mechanism:
//!   `Path::exists` `match`); missing optional executable-relative paths are
//!   skipped by their `exists`/`is_dir` guards.
//! - With `ReactorRegistry`, `Fn` is an `async fn`: it snapshots the existing
//!   paths with `GetExtensionScanPaths`, resolves the new paths into a local
//!   vector (never locking `ExtensionScanPaths`) and publishes the merged list
//!   once through the async `SetExtensionScanPaths` writer; without the
//!   feature, `Fn` keeps the synchronous signature and holds the registry
//!   mutex for the append.
//!
//! ## Limits
//!
//! - Does not create or validate the paths it pushes unconditionally: only
//!   `Ship`, `Static/Application`, legacy flat resources, Sky Target, VS Code
//!   dependency and legacy `~/.land/extensions` are existence-checked.
//! - Does not return `Err` in any current path.
//!
//! Implementation detail: `ExpandUserPath` is a private helper used only by
//! `ScanPathConfigure`.

/// Expand a leading `~/` to `$HOME/` for user-provided paths.
pub mod ExpandUserPath;

/// Resolves the extension scan paths, appends them to the shared registry and
/// returns a snapshot of the resulting list.
///
/// # Errors
///
/// Does not currently return `Err`.
///
/// Default mode only: holds the shared `ExtensionScanPaths` mutex for the whole
/// resolution so the append is atomic with respect to concurrent writers. Under
/// `ReactorRegistry` this is the `async fn` below, which resolves into a local
/// list and publishes it through the state reactor once.
#[cfg(not(feature = "ReactorRegistry"))]
pub fn Fn(
	AppState: &std::sync::Arc<ApplicationState>,
) -> Result<Vec<PathBuf>, String> {
	dev_log!(
		"extensions",
		"[Extensions] [ScanPaths] Locking ExtensionScanPaths..."
	);

	let mut ScanPathsGuard =
		AppState.Extension.Registry.ExtensionScanPaths.lock();

	Ok(AppendResolvedPaths(&mut ScanPathsGuard))
}

/// Resolves the extension scan paths, appends them to the shared registry and
/// returns a snapshot of the resulting list.
///
/// # Reactor mode
///
/// Under `ReactorRegistry` this is an `async fn`: it snapshots the existing
/// paths with the synchronous `GetExtensionScanPaths` read, appends the newly
/// resolved paths locally (never locking a registry field), and publishes the
/// merged list once through the async `SetExtensionScanPaths` writer. The
/// default mode signature is the synchronous function above.
///
/// # Errors
///
/// Does not currently return `Err`.
#[cfg(feature = "ReactorRegistry")]
pub async fn Fn(
	AppState: &std::sync::Arc<ApplicationState>,
) -> Result<Vec<PathBuf>, String> {
	dev_log!(
		"extensions",
		"[Extensions] [ScanPaths] Reading ExtensionScanPaths..."
	);

	let mut ScanPathsGuard =
		AppState.Extension.Registry.GetExtensionScanPaths();

	let ScanPaths = AppendResolvedPaths(&mut ScanPathsGuard);

	AppState.Extension.Registry.SetExtensionScanPaths(ScanPaths.clone()).await;

	Ok(ScanPaths)
}

/// Resolves the configured scan paths and appends them to `ScanPathsGuard`.
///
/// Shared by both storage modes: the caller owns how `ScanPathsGuard` is
/// obtained (a locked registry vector in default mode, a local snapshot under
/// `ReactorRegistry`). Returns a snapshot of the resulting list.
fn AppendResolvedPaths(ScanPathsGuard: &mut Vec<PathBuf>) -> Vec<PathBuf> {
	// Skip all built-in extensions when `Skip` is `1` or `true`. User scan
	// paths still run so VSIX-installed extensions remain visible.
	let SkipBuiltins = ExtensionScan::Policy::IsEnabled::Fn(
		ExtensionScan::Environment::SkipEnvKey::Const,
	);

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
		match Hosted::Environment::Read::String(
			ExtensionScan::Environment::ShipEnvKey::Const,
		) {
			Some(Override) => {
				let OverridePath = ExpandUserPath::Fn(&Override);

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

			None => {},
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
							|P: std::path::PathBuf| -> std::path::PathBuf {
								if P.exists() {
									return P.canonicalize().unwrap_or(P);
								}

								let mut Out: Vec<std::path::Component> =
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

						// Live Rest tree builtin extensions (dev / repo
						// launches): walk up to the workspace root
						// (`pnpm-workspace.yaml`) and prefer the compiled
						// tree over any bundle copy.
						if let Some(LandRoot) =
							std::env::current_exe().ok().and_then(|Exe| {
								Exe.ancestors()
									.find(|Dir| {
										Dir.join("pnpm-workspace.yaml")
											.is_file()
									})
									.map(|Dir| Dir.to_path_buf())
							}) {
							let RestExtensions = LandRoot.join(
								"Element/Rest/Target/Microsoft/VSCode/extensions",
							);

							if RestExtensions.is_dir() {
								let RestExtensions = Normalize(RestExtensions);

								dev_log!(
									"extensions",
									"[Extensions] [ScanPaths] + {} (Rest tree)",
									RestExtensions.display()
								);

								ScanPathsGuard.push(RestExtensions);
							}
						}

						// Portable package layout: `Mountain.exe` sits in
						// `app/` beside `Static/extensions` (the Tauri
						// `bundle.resources` destination for the built-in
						// tree). The `../Resources/...` probes below only
						// match the macOS `.app` bundle, so without these
						// two executable-relative probes a bundled Windows
						// launch never scanned the shipped extensions.
						// `Static/extensions` is probed first: it holds the
						// real tree, while `Static/Application/extensions`
						// may exist as an empty canonical copy.
						for (Label, Relative) in BundledStaticRoots() {
							let BundledPath = Parent.join(Relative);

							if BundledPath.is_dir() {
								// Keep the plain executable-relative path: no
								// `canonicalize()`, which on Windows adds the
								// `\\?\` verbatim prefix. `GetEnvironmentPaths`
								// hands this path to the renderer, where
								// `URI.file("\\\\?\\...")` yields a
								// `file://%3F/...` authority; the joined path
								// has no `..` segments, so it is already clean.
								dev_log!(
									"extensions",
									"[Extensions] [ScanPaths] + {} ({})",
									BundledPath.display(),
									Label
								);

								ScanPathsGuard.push(BundledPath);
							}
						}

						// New canonical path:
						// ../Resources/Static/Application/extensions.
						// Extensions land here when tauri.conf.json
						// bundle.resources maps them to
						// "Static/Application/extensions" (single source
						// layout).
						let StaticAppExtPath = Parent.join(
							ExtensionScan::Path::StaticApplicationPath::Const,
						);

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

						// Bundle layout used by the Land Tauri config:
						// ../Resources/Static/extensions (the page-relative
						// `/Static/extensions` root on disk).
						let StaticExtensionsPath = Parent.join(
							ExtensionScan::Path::StaticExtensionsPath::Const,
						);

						if StaticExtensionsPath.exists() {
							let StaticExtensionsPath =
								Normalize(StaticExtensionsPath);

							dev_log!(
								"extensions",
								"[Extensions] [ScanPaths] + {} (Static/extensions)",
								StaticExtensionsPath.display()
							);

							ScanPathsGuard.push(StaticExtensionsPath);
						}

						// Legacy flat path: ../Resources/extensions (kept for
						// backward compat while the tauri.conf.json resources
						// remap takes effect). Only added when it exists so a
						// stale path is not scanned or logged as configured.
						let ResourcesPath =
							Normalize(Parent.join(
								ExtensionScan::Path::ResourcesPath::Const,
							));

						if ResourcesPath.exists() {
							dev_log!(
								"extensions",
								"[Extensions] [ScanPaths] + {} (legacy flat \
								 resources)",
								ResourcesPath.display()
							);

							ScanPathsGuard.push(ResourcesPath);
						}

						// VS Code-style bundle layout:
						// `.app/Contents/Resources/app/extensions`.
						let ResourcesAppPath = Normalize(Parent.join(
							ExtensionScan::Path::ResourcesAppPath::Const,
						));

						dev_log!(
							"extensions",
							"[Extensions] [ScanPaths] + {}",
							ResourcesAppPath.display()
						);

						ScanPathsGuard.push(ResourcesAppPath);

						// Local `extensions` directory beside the executable
						// (Target/debug/extensions in a debug build).
						let LocalPath = Parent.join(
							ExtensionScan::Path::ExtensionsDirectoryName::Const,
						);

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
						// launch find the same built-in extensions a debug
						// build does.
						//
						// Sky Target path: where CopyVSCodeAssets copies
						// built-in extensions during the Sky build.
						let SkyTargetPath = Parent
							.join(ExtensionScan::Path::SkyTargetPath::Const);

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
						let DependencyPath = Parent
							.join(ExtensionScan::Path::DependencyPath::Const);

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
	// `Lodge` overrides the default user extensions directory. Useful for
	// per-workspace sandboxes, shared caches on CI, or running against a test
	// extensions set without polluting the user's real profile. The default
	// root comes from `Utilities::FiddeeRoot`.
	let LodgeOverride = crate::CLI::LaunchOverrides::Get()
		.ProfileDirs
		.ExtensionsDir
		.as_ref()
		.map(|Path| Path.to_string_lossy().into_owned())
		.or_else(|| {
			Hosted::Environment::Read::String(
				ExtensionScan::Environment::LodgeEnvKey::Const,
			)
		});

	match LodgeOverride {
		Some(UserOverride) => {
			let OverridePath = ExpandUserPath::Fn(&UserOverride);

			dev_log!(
				"extensions",
				"[Extensions] [ScanPaths] + {} (Lodge)",
				OverridePath.display()
			);

			ScanPathsGuard.push(OverridePath);
		},

		None => {
			let UserExtensionPath =
				crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn()
					.join(ExtensionScan::Path::ExtensionsDirectoryName::Const);

			dev_log!(
				"extensions",
				"[Extensions] [ScanPaths] + {} (User)",
				UserExtensionPath.display()
			);

			ScanPathsGuard.push(UserExtensionPath);

			// Legacy `.land` extensions directory. Pre-FIDDEE installs landed
			// here, and users may still have extensions installed at
			// `~/.land/extensions`. Scan it too when it exists, so the
			// renderer's `extensions:scanUserExtensions` IPC sees those
			// entries while the asset cache serves their paths. When the
			// directory is missing, nothing is pushed.
			match Hosted::Environment::Home::Platform() {
				Some(Home) => {
					let LandLegacy = Home
						.join(ExtensionScan::Path::LegacyUserRoot::Const)
						.join(
							ExtensionScan::Path::ExtensionsDirectoryName::Const,
						);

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

	// Additional paths via `Extend`. Mirrors
	// VS Code's `--extensions-dir=<a>:<b>:<c>` CLI. Platform-separator:
	// semicolon on Windows (matches PATHEXT), colon elsewhere.
	match Hosted::Environment::Read::String(
		ExtensionScan::Environment::ExtendEnvKey::Const,
	) {
		Some(Extras) => {
			for Candidate in
				Extras.split(Hosted::Platform::Path_List_Separator::Const)
			{
				let Trimmed = Candidate.trim();

				if Trimmed.is_empty() {
					continue;
				}

				let ExtraPath = ExpandUserPath::Fn(Trimmed);

				dev_log!(
					"extensions",
					"[Extensions] [ScanPaths] + {} (Extend)",
					ExtraPath.display()
				);

				ScanPathsGuard.push(ExtraPath);
			}
		},

		None => {},
	}

	// Development extensions path - the VS Code equivalent of
	// `--extensionDevelopmentPath=<dir>`. Extensions here always load
	// regardless of enablement state; kept separate from user-scope so a
	// broken dev extension doesn't persist into the user's profile.
	let ProbeOverride = crate::CLI::LaunchOverrides::Get()
		.ExtensionDevelopmentPath
		.first()
		.map(|Path| Path.to_string_lossy().into_owned())
		.or_else(|| {
			Hosted::Environment::Read::String(
				ExtensionScan::Environment::ProbeEnvKey::Const,
			)
		});

	match ProbeOverride {
		Some(DevExtensions) => {
			let DevPath = ExpandUserPath::Fn(&DevExtensions);

			dev_log!(
				"extensions",
				"[Extensions] [ScanPaths] + {} (Probe)",
				DevPath.display()
			);

			ScanPathsGuard.push(DevPath);
		},

		None => {},
	}

	let ScanPaths = ScanPathsGuard.clone();

	dev_log!(
		"extensions",
		"[Extensions] [ScanPaths] Configured: {:?}",
		ScanPaths
	);

	ScanPaths
}

/// Executable-relative built-in roots for the portable package layout, in
/// probe order: the dedicated `Static/extensions` destination first, then the
/// canonical `Static/Application/extensions` copy.
fn BundledStaticRoots() -> [(&'static str, &'static str); 2] {
	[
		(
			"Static/extensions (bundled)",
			ExtensionScan::Path::ExecutableStaticExtensionsPath::Const,
		),
		(
			"Static/Application/extensions (bundled canonical)",
			ExtensionScan::Path::ExecutableStaticApplicationPath::Const,
		),
	]
}

#[cfg(test)]
mod Test;

use std::path::PathBuf;

use Common::Probe::ExtensionScan;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
