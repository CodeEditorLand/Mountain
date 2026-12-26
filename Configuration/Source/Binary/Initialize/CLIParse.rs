//! # LibraryMountain::Binary::Initialize::CLIParse: CLI workspace folder resolution
//!
//! ## Contract
//!
//! - `Fn(Explicit: Vec<PathBuf>) -> Vec<PathBuf>`: resolves folders in
//!   precedence order: the explicit `--Folder` values from `CLI::Run::Fn`,
//!   `Open` env (platform-separated), top `RecentlyOpened.json` entry, CWD
//!   walk-up to a project marker (unless `Walk` is off; skipped at `/`), then
//!   HOME; existing paths are canonicalised.
//! - `MUST` return only directories: non-directory candidates are dropped with
//!   a warning (mechanism: `filter_map` + `is_dir`).
//!
//! ## Limits
//!
//! - Canonicalisation is best-effort: a path that cannot be canonicalised is
//!   returned unchanged.
//! - Does not deduplicate resolved folders or verify a `.code-workspace` file
//!   exists.
//! - `Implementation detail:` `ResolveRecentlyOpenedTopFolder` and
//!   `WalkUpToProjectRoot` serve `Fn` only.
//!
//! Schema index: this file holds the `Fn` entry point and declares its helper
//! children.

/// Read the top recently-opened workspace entry.
pub mod ResolveRecentlyOpenedTopFolder;

/// Walk up from a directory to the nearest project-root marker.
pub mod WalkUpToProjectRoot;

/// Resolve workspace folder paths from the explicit CLI folders and env.
///
/// Precedence:
///
/// 1. Every folder passed with `--Folder` (the `Explicit` argument).
/// 2. `Open` env var (colon-separated on POSIX, `;`-separated on Windows to
///    match the platform's PATH delimiter).
/// 3. The top resolvable workspace entry of
///    `~/.land/workspaces/RecentlyOpened.json` (same probe as
///    `Binary/Build/Builder/WindowBuild/WindowBuild.rs::Fn`).
/// 4. The current working directory, walked up to the nearest project marker,
///    if no other source is available AND `Walk` is enabled (`1`/`true`/
///    `yes`/`on`; default on); skipped when the CWD is the filesystem root.
/// 5. The user's HOME directory.
///
/// Non-existent / non-directory entries are dropped with a warning;
/// canonicalisation is best-effort and falls back to the raw path.
pub fn Fn(Explicit:Vec<PathBuf>) -> Vec<PathBuf> {

	let mut Collected:Vec<PathBuf> = Explicit;

	if Collected.is_empty() {
		match std::env::var("Open") {
			Ok(EnvironmentValue) => {
				let Separator = if cfg!(windows) { ';' } else { ':' };

				for Piece in EnvironmentValue.split(Separator) {
					let Piece = Piece.trim();

					if Piece.is_empty() {
						continue;
					}

					Collected.push(PathBuf::from(Piece));
				}
			},

			Err(_) => {},
		}
	}

	// Recently-opened fallback. Probe the same source of truth as
	// `BuildInitialURL` so the boot-seeded workspace agrees with the URL the
	// webview loads. Slot this between explicit CLI/env input and the CWD
	// walk-up.
	if Collected.is_empty() {
		match ResolveRecentlyOpenedTopFolder::Fn() {
			Some(Path) => {
				Collected.push(Path);
			},

			None => {},
		}
	}

	if Collected.is_empty() {
		// CWD-autoload: ON in every profile. The earlier
		// debug-only default left release `.app` launches via Finder /
		// `open` with no workspace folder (cwd=`/` after `open`,
		// `RecentlyOpened.json` may be empty/stale → tree-view empty,
		// `vscode.workspace.findFiles` returns nothing, SCM panel can't
		// find a repo). Override with `Walk=0` to keep the stock
		// VS Code "File → Open Folder" UX.
		//
		// Safety: when cwd is the filesystem root `/` (always the case
		// when launched via `open` from Finder/Dock), the walk-up
		// returns `/` itself which would scan the entire disk. Skip
		// that and fall through to the HOME fallback below.

		if std::env::var("Walk")
			.map(|Value| matches!(Value.as_str(), "1" | "true" | "yes" | "on"))
			.unwrap_or(true)

			&& let Ok(Cwd) = std::env::current_dir()

		{
			if !Cwd.parent().is_none() {
				Collected.push(WalkUpToProjectRoot::Fn(&Cwd));
			}
		}
	}

	// Final fallback: HOME directory. Reached when the binary was
	// launched via Finder / `open` (cwd=`/`), there's no
	// `RecentlyOpened.json` entry, and no `Open=` env. A workspace
	// rooted at `$HOME` lets the tree view list the user's actual
	// directories instead of showing an empty "no folder open" panel.
	// The user can still pick a more specific folder via "File → Open
	// Folder"; this just ensures something visible is there on first
	// launch.
	if Collected.is_empty()

		&& let Some(Home) = dirs::home_dir()

		&& Home.is_dir()

	{
		Collected.push(Home);
	}

	Collected
		.into_iter()
		.filter_map(|Path| {
			if !Path.is_dir() {
				crate::debug_log!(
					"workspace",

					"[LandFix:WsInit] Skipping non-directory workspace \
					 folder: {}",
					Path.display()
				);

				return None;
			}

			Path.canonicalize().ok().or(Some(Path))
		})
		.collect()
}

use std::path::{Path, PathBuf};
