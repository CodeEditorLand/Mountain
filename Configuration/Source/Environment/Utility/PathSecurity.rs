//! # Mountain::Environment::Utility::PathSecurity: workspace path access validation
//!
//! ## Contract
//!
//! - `Fn(<ApplicationState>, <PathToCheck>) -> Result<(), Error_Common::Enum>`:
//!   allows trusted system paths, refuses an untrusted workspace, allows any
//!   path when no workspace folder is registered, and otherwise requires the
//!   path to be a descendant of a registered folder (raw or canonical
//!   comparison).
//! - Refuses an empty path, an untrusted workspace, or a path outside the
//!   registered folders with `Error_Common::Enum::FileSystemPermissionDenied`
//!   (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Canonicalisation is best-effort; on failure the raw path is compared.
//! - Allows every path when the workspace is trusted but no folder is
//!   registered.
//! - The trusted-system allow-list is environment and path-segment based; it
//!   does not resolve symlinks beyond best-effort canonicalisation.

use std::path::{Path, PathBuf};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::ApplicationState::ApplicationState,
	dev_log,
};

/// A critical security helper that checks if a given filesystem path is
/// allowed for access.
///
/// The access model has two tiers:
///
/// 1. **Trusted system paths** - directories Land itself owns (user extensions,
///    agent plugins, app-support storage, bundled extension roots). These are
///    never "user content" and the extension scanner, VSIX installer, and
///    global-storage probes must be able to read/write them regardless of which
///    workspace folder is open. They bypass the workspace-folder check
///    entirely.
///
/// 2. **Workspace content** - everything else is only reachable when the
///    resolved path is a descendant of a currently registered, trusted
///    workspace folder. That's the sandbox boundary that keeps extensions from
///    rifling through `$HOME` via `vscode.workspace.fs`.
///
/// Without tier 1, the scanner's read of `~/.fcd/extensions` is
/// rejected as "Path is outside of the registered workspace folders", so
/// user-installed VSIXes never reach the Extensions sidebar even though
/// they are present on disk.
///
/// # Errors
///
/// Returns `Error_Common::Enum::FileSystemPermissionDenied` for an empty path,
/// an untrusted workspace, or a path outside the registered workspace folders.
pub fn Fn(
	ApplicationState:&ApplicationState,

	PathToCheck:&Path,
) -> Result<(), Error_Common::Enum> {
	// Per-call verification line is one of the highest-volume tags
	// (~15k hits per long session). The failure path below logs its own
	// line; the success path is auditable from IPC-side request logs.
	// Keep under `vfs-verbose` for deep debugging only.
	dev_log!(
		"vfs-verbose",
		"[EnvironmentSecurity] Verifying path: {}",
		PathToCheck.display()
	);

	// Defensive: empty path would slip through the trusted-system
	// check (no allow-list segment matches) AND the workspace-
	// descendant check (`Path::starts_with("")` returns true). Without
	// this guard, an extension probing `vscode.workspace.fs.stat("")`
	// would be authorised against ANY registered workspace folder.
	// Reject up front so the caller falls through to its not-found
	// handler.
	if PathToCheck.as_os_str().is_empty() {
		return Err(Error_Common::Enum::FileSystemPermissionDenied {
			Path:PathToCheck.to_path_buf(),
			Reason:"Empty path: caller must supply an explicit filesystem \
			        path."
				.to_string(),
		});
	}

	// Tier 1: trusted system paths bypass workspace gating. See
	// `IsTrustedSystemPath` for the complete allow-list. Scanner reads,
	// VSIX installs, agent-plugin probes, and per-extension global-storage
	// stats hit this path on every boot.
	if IsTrustedSystemPath(PathToCheck) {
		return Ok(());
	}

	if !ApplicationState
		.Workspace
		.IsTrusted
		.load(std::sync::atomic::Ordering::Relaxed)
	{
		return Err(Error_Common::Enum::FileSystemPermissionDenied {
			Path:PathToCheck.to_path_buf(),
			Reason:"Workspace is not trusted. File access is denied."
				.to_string(),
		});
	}

	let FoldersGuard = ApplicationState.Workspace.WorkSpaceFolders.lock();

	if FoldersGuard.is_empty() {
		// Allow access if no folder is open, as operations are likely on
		// user-chosen files. A stricter model could deny this.
		return Ok(());
	}

	// Use canonical paths on both sides so that prefix-matching survives
	// macOS's `/Volumes/<vol>/...` vs `/private/var/...` resolution and
	// any symlinked submodule roots. Cocoon's URI strip yields the user-
	// visible path (`/Volumes/<vol>/.../Land/Dependency/...`) while the
	// workspace folder URL stays as built from `from_directory_path` -
	// these can disagree on platforms where the resolved canonical path
	// differs from the URI-derived one (encoded mount-point indirection,
	// case-insensitive HFS+, etc.). Without this, a workspace with deep
	// submodule trees rejects every read that walks past the first level
	// even though the path is a literal descendant of the open folder.
	let CanonicalPathToCheck = Cache::PathCanon::Canonicalize::Fn(PathToCheck)
		.unwrap_or_else(|_| PathToCheck.to_path_buf());

	let IsAllowed = FoldersGuard.iter().any(|Folder| {
		let FolderPath =
			M!(Take_Ok_Or(Folder.URI.to_file_path(), P, _, return false));

		let CanonicalFolderPath =
			Cache::PathCanon::Canonicalize::Fn(&FolderPath)
				.unwrap_or_else(|_| FolderPath.clone());

		// Try both canonical-canonical AND raw-raw - either match wins.
		PathToCheck.starts_with(&FolderPath)
			|| PathToCheck.starts_with(&CanonicalFolderPath)
			|| CanonicalPathToCheck.starts_with(&FolderPath)
			|| CanonicalPathToCheck.starts_with(&CanonicalFolderPath)
	});

	if IsAllowed {
		Ok(())
	} else {
		// Surface the comparison details so a workspace-mismatch bug
		// (URL-to-path conversion, canonicalisation drift) is debuggable
		// without rebuilding. Tag is `vfs` so it appears under the
		// default `short` trace set.
		let FolderPaths:Vec<String> = FoldersGuard
			.iter()
			.map(|F| {
				F.URI
					.to_file_path()
					.map(|P| P.display().to_string())
					.unwrap_or_else(|_| format!("<bad-uri:{}>", F.URI))
			})
			.collect();

		dev_log!(
			"vfs",
			"[PathSecurity] reject path={} canonical={} folders=[{}]",
			PathToCheck.display(),
			CanonicalPathToCheck.display(),
			FolderPaths.join(", ")
		);

		Err(Error_Common::Enum::FileSystemPermissionDenied {
			Path:PathToCheck.to_path_buf(),
			Reason:"Path is outside of the registered workspace folders."
				.to_string(),
		})
	}
}

/// Return `true` when `PathToCheck` falls under a directory that Land itself
/// manages and the sandbox should not gate.
///
/// Covered roots:
///
/// - `${Lodge}` (explicit override, if set).
/// - `$HOME/.fcd/**` - the canonical namespace for user-installed extensions,
///   agent plugins, global storage, and any other FIDDEE-owned state that lives
///   outside the VS Code-style profile tree. Resolved through the
///   `Utilities::FiddeeRoot` atom.
/// - `$HOME/.land/**` - legacy alias kept for forward-compat reads of
///   pre-rename install trees so existing user data stays reachable until the
///   next install migrates it.
/// - The Mountain executable's own `extensions/`, `../Resources/extensions/`,
///   `../Resources/app/extensions/`, and
///   `../Resources/Static/Application/extensions/` neighbours - built-in
///   extension roots that ship inside the `.app` bundle.
/// - Application-support trees (`$HOME/Library/Application Support`,
///   `$XDG_CONFIG_HOME` or `~/.config`, `$XDG_DATA_HOME` or `~/.local/share`)
///   only when the path contains a `land.editor.*` segment.
/// - `${TMPDIR}` + `/tmp`, `/private/tmp`, `/var/tmp` - scratch dirs language
///   servers write their port-handoff / socket / lock files to. `TMPDIR` on
///   macOS points at `/var/folders/.../T/` but extensions hardcode
///   `/tmp/<tool>` directly.
/// - Third-party tool state under `$HOME/{.gitkraken,.gk,.copilot,
///   .config/git}` - probed by GitLens, copilot-chat, etc. Application state,
///   not user content.
/// - Bundled build-output segment matches (`Sky/Target`, `Rest/Target`,
///   `Dependency/Microsoft/Dependency/Editor/{extensions,out,product.json}`)
///   and the fixed list of read-only POSIX OS-info files (`/etc/os-release`,
///   `/proc/version`, etc.).
///
/// Anything outside this list still flows through the workspace-folder
/// check. The set is intentionally narrow: it unblocks Land's *own*
/// bookkeeping reads + cooperating neighbour-tool probes without
/// handing extensions an unbounded filesystem.
fn IsTrustedSystemPath(PathToCheck:&Path) -> bool {
	// Canonicalising is best-effort - when the path doesn't exist yet
	// (e.g. first-boot probes for `globalStorage/<extension>/state.json`)
	// `canonicalize` returns Err and we compare against the raw path.
	let Candidate = Cache::PathCanon::Canonicalize::Fn(PathToCheck)
		.unwrap_or_else(|_| PathToCheck.to_path_buf());

	match std::env::var("Lodge") {
		Ok(Override) => {
			if !Override.is_empty() {
				let OverridePath = PathBuf::from(&Override);

				if Candidate.starts_with(&OverridePath)
					|| PathToCheck.starts_with(&OverridePath)
				{
					return true;
				}
			}
		},

		Err(_) => {},
	}

	match std::env::var("HOME") {
		Ok(Home) => {
			// Primary user-scope root post-rename. Resolved through the
			// `FiddeeRoot` atom so any future rename touches a single file.
			let FiddeeRoot =
				crate::IPC::WindServiceHandlers::Utilities::FiddeeRoot::Fn();

			if Candidate.starts_with(&FiddeeRoot)
				|| PathToCheck.starts_with(&FiddeeRoot)
			{
				return true;
			}

			// Legacy alias - pre-rename installs still hold extensions and
			// recently-opened state under `~/.land`. Reads stay allow-listed
			// so existing data remains visible until the user reinstalls or
			// migrates to `~/.fcd`.
			let LandRoot = PathBuf::from(&Home).join(".land");

			if Candidate.starts_with(&LandRoot)
				|| PathToCheck.starts_with(&LandRoot)
			{
				return true;
			}

			// macOS / Linux Application-Support trees that host Land's
			// per-profile state. `land.editor.*` prefix matches every build
			// profile variant.
			let MacAppSupport =
				PathBuf::from(&Home).join("Library/Application Support");

			if (Candidate.starts_with(&MacAppSupport)
				|| PathToCheck.starts_with(&MacAppSupport))
				&& ContainsLandEditorSegment(PathToCheck)
			{
				return true;
			}

			let XdgConfig = std::env::var("XDG_CONFIG_HOME")
				.map(PathBuf::from)
				.unwrap_or_else(|_| PathBuf::from(&Home).join(".config"));

			if (Candidate.starts_with(&XdgConfig)
				|| PathToCheck.starts_with(&XdgConfig))
				&& ContainsLandEditorSegment(PathToCheck)
			{
				return true;
			}

			let XdgData = std::env::var("XDG_DATA_HOME")
				.map(PathBuf::from)
				.unwrap_or_else(|_| PathBuf::from(&Home).join(".local/share"));

			if (Candidate.starts_with(&XdgData)
				|| PathToCheck.starts_with(&XdgData))
				&& ContainsLandEditorSegment(PathToCheck)
			{
				return true;
			}
		},

		Err(_) => {},
	}

	match std::env::current_exe() {
		Ok(Exe) => {
			match Exe.parent() {
				Some(ExeParent) => {
					let BundleRoots = [
						ExeParent.join("extensions"),
						ExeParent.join("../Resources/extensions"),
						ExeParent.join("../Resources/app/extensions"),
						// Canonical bundle layout: tauri.conf.json maps Sky's
						// Static/Application/extensions into
						// Contents/Resources/Static/Application/extensions.
						// This is the path ScanPathConfigure adds first and it
						// must bypass the workspace-folder gate.
						ExeParent
							.join("../Resources/Static/Application/extensions"),
					];

					for Root in BundleRoots {
						let Normalised =
							Cache::PathCanon::Canonicalize::Fn(&Root)
								.unwrap_or(Root.clone());

						if Candidate.starts_with(&Normalised)
							|| PathToCheck.starts_with(&Root)
						{
							return true;
						}
					}
				},

				None => {},
			}
		},

		Err(_) => {},
	}

	// Sky / Dependency bundled extension trees. These are debug-profile
	// layouts where the scanner reaches the bundle root via relative hops
	// from the Mountain executable directory - canonicalising already
	// resolves that, but we also fall back to a path-segment match so a
	// missing file (first-boot probe) still clears the check.
	if ContainsPathSegments(
		PathToCheck,
		&["Sky", "Target", "Static", "Application", "extensions"],
	) || ContainsPathSegments(
		PathToCheck,
		&["Dependency", "Microsoft", "Dependency", "Editor", "extensions"],
	) {
		return true;
	}

	// Sky's Target tree as a whole is build output Land controls (product.json,
	// nls bundles, package.json, workbench bundle artifacts). gitlens reads
	// `Sky/Target/product.json` to detect the host product; the workbench reads
	// its own bundled metadata. None of these are user content - allowing the
	// whole `Sky/Target/` subtree mirrors the bundled-extension carve-out
	// above and keeps third-party probes from getting "outside workspace"
	// rejections for files Land itself shipped.
	let Bundled = ContainsPathSegments(PathToCheck, &["Sky", "Target"])
		|| ContainsPathSegments(PathToCheck, &["Rest", "Target"])
		|| ContainsPathSegments(
			PathToCheck,
			&["Dependency", "Microsoft", "Dependency", "Editor", "out"],
		)
		|| ContainsPathSegments(
			PathToCheck,
			&[
				"Dependency",
				"Microsoft",
				"Dependency",
				"Editor",
				"product.json",
			],
		);

	if Bundled {
		return true;
	}

	match std::env::var("TMPDIR") {
		Ok(TempDir) => {
			let TempPath = PathBuf::from(&TempDir);

			if !TempPath.as_os_str().is_empty()
				&& (Candidate.starts_with(&TempPath)
					|| PathToCheck.starts_with(&TempPath))
			{
				return true;
			}
		},

		Err(_) => {},
	}

	// Platform-conventional scratch roots that don't show up in `TMPDIR`
	// on macOS/Linux. Language servers (ruby-lsp, solargraph, jdtls,
	// pyright, ...) write port-handoff / reporter / socket files under
	// `/tmp/<tool>/` as a matter of course. `/var/folders/.../T/` IS
	// covered by `TMPDIR` on macOS, but `/tmp` and `/private/tmp` are
	// the ones extensions actually target. Guarding these under the
	// system-trust tier is safe: extensions run inside Cocoon's Node
	// host, which already has unconstrained process-level filesystem
	// access - the sandbox only gates IPC round-trips through Mountain,
	// not the extension's own `fs.writeFileSync`.
	for Root in ["/tmp", "/private/tmp", "/var/tmp"] {
		let RootPath = PathBuf::from(Root);

		if Candidate.starts_with(&RootPath)
			|| PathToCheck.starts_with(&RootPath)
		{
			return true;
		}
	}

	// Third-party tool state directories extensions commonly probe.
	// GitLens stats `~/.gitkraken/workspaces/workspaces.json` to offer a
	// "Open in GitKraken" menu; copilot-chat stats `~/.copilot/` for
	// cached completions. These live outside Land's namespace but are
	// not user-content either - they're application state from another
	// tool, safe to read/stat.
	match std::env::var("HOME") {
		Ok(Home) => {
			for Suffix in [".gitkraken", ".gk", ".copilot", ".config/git"] {
				let ToolRoot = PathBuf::from(&Home).join(Suffix);

				if Candidate.starts_with(&ToolRoot)
					|| PathToCheck.starts_with(&ToolRoot)
				{
					return true;
				}
			}
		},

		Err(_) => {},
	}

	// Read-only POSIX OS-info files. Many extensions (csharp, ruby-lsp,
	// rust-analyzer, debug adapters, telemetry SDKs) probe these to
	// branch on distro / kernel for spawning the correct binary. They
	// are world-readable system files - the workspace-folder check
	// rejects them as "outside workspace" but there's no plausible
	// abuse vector. Match by full equality to keep the carve-out tight.
	for SystemFile in [
		"/etc/os-release",
		"/etc/lsb-release",
		"/etc/system-release",
		"/etc/redhat-release",
		"/etc/SuSE-release",
		"/etc/debian_version",
		"/etc/alpine-release",
		"/etc/machine-id",
		"/etc/timezone",
		"/etc/localtime",
		"/proc/version",
		"/proc/cpuinfo",
		"/proc/meminfo",
		"/proc/self/status",
		"/proc/self/cgroup",
	] {
		let SysPath = PathBuf::from(SystemFile);

		if Candidate == SysPath || PathToCheck == SysPath {
			return true;
		}
	}

	false
}

/// True when `path` contains a path component whose name starts with
/// `land.editor.`. Used to tighten the Application-Support / XDG checks so
/// we only trust directories that Land itself provisioned, not every file
/// under `$HOME/Library/Application Support`.
fn ContainsLandEditorSegment(path:&Path) -> bool {
	path.components().any(|Component| {
		Component
			.as_os_str()
			.to_str()
			.map(|Name| Name.starts_with("land.editor."))
			.unwrap_or(false)
	})
}

/// True when every element of `segments` appears in order as consecutive
/// path components of `path`. Used to match Sky / Dependency extension
/// roots regardless of which relative-path prefix the scanner used.
fn ContainsPathSegments(path:&Path, segments:&[&str]) -> bool {
	let Names:Vec<&str> =
		path.components().filter_map(|C| C.as_os_str().to_str()).collect();

	if segments.is_empty() || Names.len() < segments.len() {
		return false;
	}

	Names
		.windows(segments.len())
		.any(|Window| Window.iter().zip(segments.iter()).all(|(A, B)| A == B))
}
