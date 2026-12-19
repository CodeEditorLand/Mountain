//! # Mountain::Binary::Initialize::CLIParse: CLI workspace folder resolution
//!
//! ## Contract
//!
//! - `Parse() -> Option<PathBuf>`: returns the first CLI argument ending in
//!   `.code-workspace`.
//! - `HasWorkSpaceArgument() -> bool`: returns `Parse().is_some()`.
//! - `ParseWorkSpaceFolders() -> Vec<PathBuf>`: resolves folders in precedence
//!   order: `--folder`/`-F` pairs, positional directories, `Open` env
//!   (platform-separated), top `RecentlyOpened.json` entry, CWD walk-up to a
//!   project marker (unless `Walk` is off; skipped at `/`), then HOME; existing
//!   paths are canonicalised.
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

/// Parse CLI arguments and extract a workspace file path.
///
/// Looks for a `.code-workspace` file argument in the command-line arguments
/// and returns the first match, or `None` when no argument has that suffix.
pub fn Parse() -> Option<PathBuf> {
	let CLIArgs:Vec<String> = std::env::args().collect();

	let WorkSpacePathArgument =
		CLIArgs.iter().find(|Argument| Argument.ends_with(".code-workspace"));

	WorkSpacePathArgument.map(|PathString| PathBuf::from(PathString))
}

/// Check if a workspace argument was provided.
///
/// Returns `true` when a `.code-workspace` argument is present in CLI args.
pub fn HasWorkSpaceArgument() -> bool { Parse().is_some() }

/// Parse workspace folder paths from CLI / env with the following precedence:
///
/// 1. Every `--folder <path>` / `-F <path>` pair on the command line
///    (repeatable).
/// 2. Any non-flag positional argument that resolves to an existing directory
///    (convention used when the user drags a folder onto the app).
/// 3. `Open` env var (colon-separated on POSIX, `;`-separated on Windows to
///    match the platform's PATH delimiter).
/// 4. The top resolvable workspace entry of
///    `~/.land/workspaces/RecentlyOpened.json` (same probe as
///    `Binary/Build/WindowBuild.rs::BuildInitialURL`).
/// 5. The current working directory, walked up to the nearest project marker,
///    if no other source is available AND `Walk` is enabled (`1`/`true`/
///    `yes`/`on`; default on); skipped when the CWD is the filesystem root.
/// 6. The user's HOME directory.
///
/// Non-existent / non-directory entries are dropped with a warning;
/// canonicalisation is best-effort and falls back to the raw path.
pub fn ParseWorkSpaceFolders() -> Vec<PathBuf> {
	let mut Collected:Vec<PathBuf> = Vec::new();

	let CLIArgs:Vec<String> = std::env::args().skip(1).collect();

	let mut Index = 0;

	while Index < CLIArgs.len() {
		let Argument = &CLIArgs[Index];

		if (Argument == "--folder" || Argument == "-F")
			&& Index + 1 < CLIArgs.len()
		{
			Collected.push(PathBuf::from(&CLIArgs[Index + 1]));

			Index += 2;

			continue;
		}

		// Positional existing-directory argument. Skip flags + workspace files.
		if !Argument.starts_with('-') && !Argument.ends_with(".code-workspace")
		{
			let Candidate = PathBuf::from(Argument);

			if Candidate.is_dir() {
				Collected.push(Candidate);
			}
		}

		Index += 1;
	}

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
		let AutoloadCwd = std::env::var("Walk")
			.map(|Value| matches!(Value.as_str(), "1" | "true" | "yes" | "on"))
			.unwrap_or(true);

		if AutoloadCwd && let Ok(Cwd) = std::env::current_dir() {
			let IsFilesystemRoot = Cwd.parent().is_none();

			if !IsFilesystemRoot {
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
				eprintln!(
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
	let Probe = |Entry:&serde_json::Value| -> Option<String> {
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
	};

	let Raw = Workspaces.iter().find_map(Probe)?;

	let Normalised =
		Raw.strip_prefix("file://").unwrap_or(Raw.as_str()).to_string();

	let Candidate = PathBuf::from(&Normalised);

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
