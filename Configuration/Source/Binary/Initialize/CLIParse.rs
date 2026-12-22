//! # LibraryMountain::Binary::Initialize::CLIParse: CLI workspace folder resolution
//!
//! ## Contract
//!
//! - `ParseWorkSpaceFolders(Explicit: Vec<PathBuf>) -> Vec<PathBuf>`: resolves
//!   folders in precedence order: the explicit `--Folder` values from
//!   `CLI::Run::Fn`, `Open` env (platform-separated), top `RecentlyOpened.json`
//!   entry, CWD walk-up to a project marker (unless `Walk` is off; skipped at
//!   `/`), then HOME; existing paths are canonicalised.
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
//!   `WalkUpToProjectRoot` serve `ParseWorkSpaceFolders` only.

use std::path::{Path, PathBuf};

/// Resolve workspace folder paths from the explicit CLI folders and env.
///
/// Precedence:
///
/// 1. Every folder passed with `--Folder` (the `Explicit` argument).
/// 2. `Open` env var (colon-separated on POSIX, `;`-separated on Windows to
///    match the platform's PATH delimiter).
/// 3. The top resolvable workspace entry of
///    `~/.land/workspaces/RecentlyOpened.json` (same probe as
///    `Binary/Build/WindowBuild.rs::BuildInitialURL`).
/// 4. The current working directory, walked up to the nearest project marker,
///    if no other source is available AND `Walk` is enabled (`1`/`true`/
///    `yes`/`on`; default on); skipped when the CWD is the filesystem root.
/// 5. The user's HOME directory.
///
/// Non-existent / non-directory entries are dropped with a warning;
/// canonicalisation is best-effort and falls back to the raw path.
pub fn ParseWorkSpaceFolders(Explicit:Vec<PathBuf>) -> Vec<PathBuf> {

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
		match ResolveRecentlyOpenedTopFolder() {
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
				Collected.push(WalkUpToProjectRoot(&Cwd));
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

/// Read `~/.land/workspaces/RecentlyOpened.json`'s top workspace entry and
/// resolve it to a directory path. Mirrors the probe used by
/// `Binary/Build/WindowBuild.rs::BuildInitialURL` so the boot-seeded
/// workspace folder agrees with the URL the webview actually loads. Returns
/// `None` when the file is missing/malformed, the entry has no resolvable
/// path, the path doesn't exist on disk, or it isn't a directory.
fn ResolveRecentlyOpenedTopFolder() -> Option<PathBuf> {

	use crate::IPC::WindServiceHandlers::Utilities::RecentlyOpened::Read::Fn as ReadRecentlyOpened;

	let Recent = ReadRecentlyOpened().ok()?;

	let Workspaces = M!(Recent |> Key("workspaces") |> Listed)?;

	// Same priority order as BuildInitialURL: own writer's `uri`,
	// VS Code's `folderUri`/`folderUri.path`, then `workspace.configPath.path`.

	let Raw = Workspaces.iter().find_map(
		|Entry:&serde_json::Value| -> Option<String> {
			M!(Entry
			|> Key("uri")
			|> Texted
			|> Map(str::to_string)
			|> Or_Else(|| M!(Entry
				|> Key("folderUri")
				|> Texted
				|> Map(str::to_string)))
			|> Or_Else(|| M!(Entry
				|> Key("folderUri")
				|> Child("path")
				|> Texted
				|> Map(str::to_string)))
			|> Or_Else(|| M!(Entry
				|> Key("workspace")
				|> Child("configPath")
				|> Child("path")
				|> Texted
				|> Map(str::to_string))))
		},
	)?;

	// A full `file://` URI is decoded through `Url::to_file_path` (percent
	// escapes and the Windows `/C:/...` drive form); a `folderUri.path` value
	// is a URI path, which on Windows is `/C:/...` too. A bare path passes
	// through unchanged.
	let Candidate = if Raw.starts_with("file://") {
		crate::IPC::URIComponents::FromFilePath::ToPath(&Raw)
	} else {
		#[cfg(windows)]
		{
			let Text = Raw.as_str();

			if Text.len() >= 3
				&& Text.starts_with('/')

				&& Text.as_bytes()[1].is_ascii_alphabetic()

				&& Text.as_bytes()[2] == b':'
			{
				PathBuf::from(&Text[1..])
			} else {
				PathBuf::from(&Raw)
			}
		}

		#[cfg(not(windows))]
		{
			PathBuf::from(&Raw)
		}
	};

	match Candidate.is_dir() {
		true => Some(Candidate),

		false => None,
	}
}

/// Walk up from `Start` looking for a project-root marker (`Cargo.toml`,
/// `package.json`, `.git`, `pyproject.toml`, `go.mod`, `pnpm-workspace.yaml`,
/// `deno.json`, `deno.jsonc`). Returns the first ancestor that owns one, or
/// `Start` itself when nothing matches before the filesystem root.
///
/// Why: when a developer launches the binary from a `Target/debug/` build
/// directory, `current_dir()` is the build folder, which has no source files.
/// Walking up to the nearest project root gives extensions a workspace folder
/// they can actually scan.
fn WalkUpToProjectRoot(Start:&Path) -> PathBuf {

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
