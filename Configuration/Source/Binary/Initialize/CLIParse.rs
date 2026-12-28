//! # LibraryMountain::Binary::Initialize::CLIParse: CLI workspace launch resolution
//!
//! ## Contract
//!
//! - `Fn(Explicit: Vec<PathBuf>, Workspace: Option<PathBuf>) ->
//!   Outcome::Struct`: resolves the boot workspace in precedence order: an
//!   explicit `--Workspace` file (or a `.code-workspace` path passed through
//!   `--Folder`), explicit `--Folder` values, `Open` env entries
//!   (platform-separated; `.code-workspace` files enter workspace mode,
//!   directories enter single-folder mode), top `RecentlyOpened.json` entry,
//!   CWD walk-up to a project marker (unless `Walk` is off; skipped at `/`),
//!   then HOME; existing directory paths are canonicalised.
//! - A `.code-workspace` file is read and parsed through
//!   `ParseWorkspaceFile::Fn`: its folders (relative or absolute `path` and
//!   `uri` entries) become `WorkspaceFolders`, the file becomes
//!   `WorkspaceFile`, and its stem becomes `WorkspaceName`. Workspace-file mode
//!   wins over any directory candidates so the boot state, the initial window
//!   query and the renderer's workspace identifier agree.
//! - `MUST` return only directories in `Folders`: non-directory candidates are
//!   dropped with a warning (mechanism: `filter_map` + `is_dir`).
//!
//! ## Limits
//!
//! - Canonicalisation is best-effort: a path that cannot be canonicalised is
//!   returned unchanged. Windows verbatim prefixes (`\\?\`) are stripped from
//!   the resolved workspace file so it matches the path the workbench sees.
//! - Does not deduplicate resolved folders; a workspace file whose JSON is
//!   malformed or unreadable is logged and ignored, falling back to directory
//!   resolution.
//! - `Implementation detail:` `ResolveRecentlyOpenedTopFolder` and
//!   `WalkUpToProjectRoot` serve `Fn` only; `IsWorkspaceFile` also serves
//!   `Binary::Main::Entry::Parse::Run`.
//!
//! Schema index: this file holds the `Fn` entry point and declares its helper
//! children.

/// Whether a path is an existing `.code-workspace` file.
pub mod IsWorkspaceFile;

/// The resolved launch workspace.
pub mod Outcome;

/// Read the top recently-opened workspace entry.
pub mod ResolveRecentlyOpenedTopFolder;

/// Walk up from a directory to the nearest project-root marker.
pub mod WalkUpToProjectRoot;

/// Resolve the boot workspace from the explicit CLI values and env.
///
/// Precedence:
///
/// 1. `--Workspace` (or a `.code-workspace` path passed with `--Folder`).
/// 2. Every directory passed with `--Folder` (the `Explicit` argument).
/// 3. `Open` env var (colon-separated on POSIX, `;`-separated on Windows to
///    match the platform's PATH delimiter); a `.code-workspace` file opens
///    multi-root workspace mode.
/// 4. The top resolvable workspace entry of
///    `~/.land/workspaces/RecentlyOpened.json` (same probe as
///    `Binary/Build/Builder/WindowBuild/WindowBuild.rs::Fn`).
/// 5. The current working directory, walked up to the nearest project marker,
///    if no other source is available AND `Walk` is enabled (`1`/`true`/
///    `yes`/`on`; default on); skipped when the CWD is the filesystem root.
/// 6. The user's HOME directory.
///
/// Non-existent / non-directory folder entries are dropped with a warning;
/// canonicalisation is best-effort and falls back to the raw path.
pub fn Fn(Explicit:Vec<PathBuf>, Workspace:Option<PathBuf>) -> Outcome::Struct {
	let mut RequestedWorkspace:Option<PathBuf> = Workspace;

	let mut RequestedFolders:Vec<PathBuf> = Vec::new();

	for Path in Explicit {
		if IsWorkspaceFile::Fn(&Path) {
			if RequestedWorkspace.is_none() {
				RequestedWorkspace = Some(Path);
			}
		} else {
			RequestedFolders.push(Path);
		}
	}

	let mut ResolvedWorkspace:Option<(PathBuf, ParseWorkspaceFile::Struct)> =
		None;

	if let Some(Path) = RequestedWorkspace {
		ResolvedWorkspace = LoadWorkspace(&Path);
	}

	let mut Collected:Vec<PathBuf> = RequestedFolders;

	if ResolvedWorkspace.is_none() && Collected.is_empty() {
		match std::env::var("Open") {
			Ok(EnvironmentValue) => {
				let Separator = Hosted::Platform::Path_List_Separator::Const;

				for Piece in EnvironmentValue.split(Separator) {
					let Piece = Piece.trim();

					if Piece.is_empty() {
						continue;
					}

					let Path = PathBuf::from(Piece);

					if IsWorkspaceFile::Fn(&Path) {
						if ResolvedWorkspace.is_none() {
							ResolvedWorkspace = LoadWorkspace(&Path);
						}
					} else {
						Collected.push(Path);
					}
				}
			},

			Err(_) => {},
		}
	}

	// Recently-opened fallback. Probe the same source of truth as
	// `BuildInitialURL` so the boot-seeded workspace agrees with the URL the
	// webview loads. Slot this between explicit CLI/env input and the CWD
	// walk-up.
	if ResolvedWorkspace.is_none() && Collected.is_empty() {
		match ResolveRecentlyOpenedTopFolder::Fn() {
			Some(Path) => {
				Collected.push(Path);
			},

			None => {},
		}
	}

	if ResolvedWorkspace.is_none() && Collected.is_empty() {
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
			.map(|Value| Hosted::Text::Truthy::Fn(&Value))
			.unwrap_or(true)
			&& let Ok(CWD) = std::env::current_dir()
		{
			if !CWD.parent().is_none() {
				Collected.push(WalkUpToProjectRoot::Fn(&CWD));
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
	if ResolvedWorkspace.is_none()
		&& Collected.is_empty()
		&& let Some(Home) = dirs::home_dir()
		&& Home.is_dir()
	{
		Collected.push(Home);
	}

	if let Some((WorkspaceFile, Document)) = ResolvedWorkspace {
		return Outcome::Struct {
			Folders:Vec::new(),

			WorkspaceFile:Some(WorkspaceFile),

			WorkspaceFolders:Document.Folders,

			WorkspaceName:Some(Document.Name),
		};
	}

	let Folders = Collected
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
		.collect();

	Outcome::Struct {
		Folders,

		WorkspaceFile:None,

		WorkspaceFolders:Vec::new(),

		WorkspaceName:None,
	}
}

/// Reads and parses one `.code-workspace` file, normalising the stored path.
fn LoadWorkspace(Path:&Path) -> Option<(PathBuf, ParseWorkspaceFile::Struct)> {
	let Canonical = NormalizePath(
		Path.canonicalize().unwrap_or_else(|_| Path.to_path_buf()),
	);

	let Contents = match std::fs::read_to_string(&Canonical) {
		Ok(Contents) => Contents,

		Err(Error) => {
			crate::debug_log!(
				"workspace",
				"[LandFix:WsInit] Failed to read workspace file {}: {}",
				Canonical.display(),
				Error
			);

			return None;
		},
	};

	match ParseWorkspaceFile::Fn(&Contents, &Canonical) {
		Some(Document) => Some((Canonical, Document)),

		None => {
			crate::debug_log!(
				"workspace",
				"[LandFix:WsInit] Failed to parse workspace file {}",
				Canonical.display()
			);

			None
		},
	}
}

/// Strips the Windows verbatim prefix (`\\?\`) while preserving UNC paths.
fn NormalizePath(Path:PathBuf) -> PathBuf {
	let Text = Path.to_string_lossy().into_owned();

	if let Some(Rest) = Text.strip_prefix("\\\\?\\UNC\\") {
		PathBuf::from(format!("\\\\{Rest}"))
	} else if let Some(Rest) = Text.strip_prefix("\\\\?\\") {
		PathBuf::from(Rest)
	} else {
		Path
	}
}

use std::path::{Path, PathBuf};

use crate::Environment::Workspace::WorkspaceProvider::ParseWorkspaceFile;

#[cfg(test)]
mod Test;
