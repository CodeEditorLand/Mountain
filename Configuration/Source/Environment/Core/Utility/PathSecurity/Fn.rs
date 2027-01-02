//! # LibraryMountain::Environment::Core::Utility::PathSecurity::Fn: A critical security helper that checks if a given filesystem path is allowed for access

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
/// Without tier 1, the scanner's read of `~/.fiddee/extensions` is
/// rejected as "Path is outside of the registered workspace folders", so
/// user-installed VSIXes never reach the Extensions sidebar even though
/// they are present on disk.
///
/// # Errors
///
/// Returns `Error_Common::Enum::FileSystemPermissionDenied` for an empty path,
/// an untrusted workspace, or a path outside the registered workspace folders.
pub fn Fn(
	ApplicationState: &ApplicationState,

	PathToCheck: &Path,
) -> Result<(), Error_Common::ErrorCommon> {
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
		return Err(Error_Common::ErrorCommon::FileSystemPermissionDenied {
			Path: PathToCheck.to_path_buf(),
			Reason: "Empty path: caller must supply an explicit filesystem \
			        path."
				.to_string(),
		});
	}

	// Tier 1: trusted system paths bypass workspace gating. See
	// `IsTrustedSystemPath` for the complete allow-list. Scanner reads,
	// VSIX installs, agent-plugin probes, and per-extension global-storage
	// stats hit this path on every boot.
	if IsTrustedSystemPath::Fn(PathToCheck) {
		return Ok(());
	}

	// Tier 1b: every root `ScanPathConfigure` registered is Land-owned
	// extension state. This covers portable built-in roots and launch-custom
	// roots (`Lodge`/`--extensions-dir`, `Probe`/`--extensionDevelopmentPath`,
	// `Extend`) without re-resolving the launch overrides here.
	if super::IsRegisteredExtensionScanPath::Fn(ApplicationState, PathToCheck) {
		return Ok(());
	}

	// Workspace trust is decided by the single authorization evaluator; a
	// prompt (untrusted or unknown workspace) is enforced as the same refusal
	// this gate has always returned, and the refusal is audited.
	let Trusted = ApplicationState.Workspace.GetTrustStatus();

	let Policy = Hosted::Authorization::Policy {
		WorkspaceTrusted: Some(Trusted),

		..Default::default()
	};

	let Requirements = [Hosted::Authorization::Requirement::WorkspaceTrust];

	// `Permits` is allocation-free on the trusted hot path; the audit record is
	// built only when the evaluator refuses.
	if !Hosted::Authorization::Permits(&Requirements, &Policy) {
		let Outcome = Hosted::Authorization::Evaluate(&Requirements, &Policy);

		let _ = Outcome.Audit.Record();

		return Err(Error_Common::ErrorCommon::FileSystemPermissionDenied {
			Path: PathToCheck.to_path_buf(),
			Reason: "Workspace is not trusted. File access is denied."
				.to_string(),
		});
	}

	let FoldersGuard = ApplicationState.Workspace.GetWorkSpaceFolders();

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

	if FoldersGuard.iter().any(|Folder| {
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
	}) {
		Ok(())
	} else {
		// Surface the comparison details so a workspace-mismatch bug
		// (URL-to-path conversion, canonicalisation drift) is debuggable
		// without rebuilding. Tag is `vfs` so it appears under the
		// default `short` trace set.
		let FolderPaths: Vec<String> = FoldersGuard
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

		Err(Error_Common::ErrorCommon::FileSystemPermissionDenied {
			Path: PathToCheck.to_path_buf(),
			Reason: "Path is outside of the registered workspace folders."
				.to_string(),
		})
	}
}

use std::path::{Path, PathBuf};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
use super::IsTrustedSystemPath;
