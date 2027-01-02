//! # LibraryMountain::Environment::Core::Utility::PathSecurity::IsTrustedSystemPath: return `true` when `PathToCheck` falls under a directory that Land itself manages and the sandbox should not gate

/// Return `true` when `PathToCheck` falls under a directory that Land itself
/// manages and the sandbox should not gate.
///
/// Covered roots:
///
/// - `${Lodge}` (explicit override, if set).
/// - `$HOME/.fiddee/**` - the canonical namespace for user-installed
///   extensions, agent plugins, global storage, and any other FIDDEE-owned
///   state that lives outside the VS Code-style profile tree. Resolved through
///   the `Utilities::FiddeeRoot` atom.
/// - `$HOME/.land/**` (`Common::Probe::Root::Root::Legacy::Const`) - legacy
///   alias kept for forward-compat reads of pre-rename install trees so
///   existing user data stays reachable until the next install migrates it.
/// - The executable-relative bundle roots in `Common::Probe::Bundle::Table`
///   (`extensions/`, `../Resources/extensions/`, ...) - built-in extension
///   roots that ship inside the `.app` bundle.
/// - The application-support trees in `Common::Probe::Root::Root::Table::Const`
///   (`$HOME/Library/Application Support`, `$XDG_CONFIG_HOME` or `~/.config`,
///   `$XDG_DATA_HOME` or `~/.local/share`) only when the path contains a
///   `Common::Probe::Root::Segment::SegmentPrefix::Const` segment.
/// - `${TMPDIR}` + `Common::Probe::Scratch::Table::Const` (`/tmp`,
///   `/private/tmp`, `/var/tmp`) - scratch dirs language servers write their
///   port-handoff / socket / lock files to. `TMPDIR` on macOS points at
///   `/var/folders/.../T/` but extensions hardcode `/tmp/<tool>` directly.
/// - The third-party tool state roots in `Common::Probe::ToolState::Table` -
///   probed by GitLens, copilot-chat, etc. Application state, not user content.
/// - The bundled build-output segment patterns in
///   `Common::Probe::Segment::Table` (`Sky/Target`, `Rest/Target`, ...) and the
///   read-only POSIX OS-info files in `Common::Probe::OSInfo::Table::Const`
///   (`/etc/os-release`, `/proc/version`, ...).
///
/// Anything outside this list still flows through the workspace-folder
/// check. The set is intentionally narrow: it unblocks Land's *own*
/// bookkeeping reads + cooperating neighbour-tool probes without
/// handing extensions an unbounded filesystem.
pub(crate) fn Fn(PathToCheck: &Path) -> bool {
	// Canonicalising is best-effort - when the path doesn't exist yet
	// (e.g. first-boot probes for `globalStorage/<extension>/state.json`)
	// `canonicalize` returns Err and we compare against the raw path.
	let Candidate = Cache::PathCanon::Canonicalize::Fn(PathToCheck)
		.unwrap_or_else(|_| PathToCheck.to_path_buf());

	match Hosted::Environment::Read::String("Lodge") {
		Some(Override) => {
			if !Override.is_empty() {
				let OverridePath = PathBuf::from(&Override);

				if Candidate.starts_with(&OverridePath)
					|| PathToCheck.starts_with(&OverridePath)
				{
					return true;
				}
			}
		},

		None => {},
	}

	// Primary user-scope root post-rename. Resolved through the `FiddeeRoot`
	// atom so any future rename touches a single file; the atom resolves the
	// platform home itself, so this check works even where `HOME` is unset
	// (Windows uses `USERPROFILE`).
	let FiddeeRoot =
		crate::IPC::WindServiceHandlers::Shared::Utilities::Path::FiddeeRoot::Fn();

	if Candidate.starts_with(&FiddeeRoot)
		|| PathToCheck.starts_with(&FiddeeRoot)
	{
		return true;
	}

	// `HOME` is not set on Windows; `Hosted::Environment::Home::Platform()` resolves the platform
	// home directory (`HOME` on Unix, the profile directory on Windows).
	match Hosted::Environment::Home::Platform() {
		Some(Home) => {
			// Legacy alias - pre-rename installs still hold extensions and
			// recently-opened state under `~/.land`. Reads stay allow-listed
			// so existing data remains visible until the user reinstalls or
			// migrates to `~/.fiddee`.
			let LandRoot = Home.join(Common::Probe::Root::Root::Legacy::Const);

			if Candidate.starts_with(&LandRoot)
				|| PathToCheck.starts_with(&LandRoot)
			{
				return true;
			}

			// macOS / Linux Application-Support trees that host Land's
			// per-profile state. Only directories carrying a
			// `land.editor.*` segment are trusted so we never expose every
			// unrelated file under `$HOME/Library/Application Support`.
			for Suffix in Common::Probe::Root::Root::Table::Const {
				let RootPath =
					Common::Probe::Root::Lookup::Resolve::Fn(&Home, Suffix);

				if (Candidate.starts_with(&RootPath)
					|| PathToCheck.starts_with(&RootPath))
					&& ContainsLandEditorSegment::Fn(PathToCheck)
				{
					return true;
				}
			}
		},

		None => {},
	}

	match std::env::current_exe() {
		Ok(Exe) => {
			match Exe.parent() {
				Some(ExeParent) => {
					for Suffix in Common::Probe::Bundle::Table {
						let Root = ExeParent.join(Suffix);

						if Candidate.starts_with(
							&Cache::PathCanon::Canonicalize::Fn(&Root)
								.unwrap_or(Root.clone()),
						) || PathToCheck.starts_with(&Root)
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
	// missing file (first-boot probe) still clears the check. Sky's Target
	// tree as a whole is build output Land controls (product.json, nls
	// bundles, package.json, workbench bundle artifacts); gitlens reads
	// `Sky/Target/product.json` to detect the host product and the workbench
	// reads its own bundled metadata. None of these are user content.
	for Segments in Common::Probe::Segment::Table {
		if ContainsPathSegments::Fn(PathToCheck, *Segments) {
			return true;
		}
	}

	match Hosted::Environment::Read::String("TMPDIR") {
		Some(TempDir) => {
			let TempPath = PathBuf::from(&TempDir);

			if !TempPath.as_os_str().is_empty()
				&& (Candidate.starts_with(&TempPath)
					|| PathToCheck.starts_with(&TempPath))
			{
				return true;
			}
		},

		None => {},
	}

	// `TMPDIR` is a POSIX convention; on Windows the temp root comes from
	// `TEMP`/`TMP`, which `std::env::temp_dir()` resolves on every platform.
	let SystemTemp = std::env::temp_dir();

	if !SystemTemp.as_os_str().is_empty()
		&& (Candidate.starts_with(&SystemTemp)
			|| PathToCheck.starts_with(&SystemTemp))
	{
		return true;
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
	for Root in Common::Probe::Scratch::Table::Const {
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
	match Hosted::Environment::Home::Platform() {
		Some(Home) => {
			for Suffix in Common::Probe::ToolState::Table {
				let ToolRoot = Home.join(Suffix);

				if Candidate.starts_with(&ToolRoot)
					|| PathToCheck.starts_with(&ToolRoot)
				{
					return true;
				}
			}
		},

		None => {},
	}

	// Read-only POSIX OS-info files. Many extensions (csharp, ruby-lsp,
	// rust-analyzer, debug adapters, telemetry SDKs) probe these to
	// branch on distro / kernel for spawning the correct binary. They
	// are world-readable system files - the workspace-folder check
	// rejects them as "outside workspace" but there's no plausible
	// abuse vector. Match by full equality to keep the carve-out tight.
	if Common::Probe::OSInfo::Fn::Fn(&Candidate)
		|| Common::Probe::OSInfo::Fn::Fn(PathToCheck)
	{
		return true;
	}

	false
}

use std::path::{Path, PathBuf};

use Common::Error::Common as Error_Common;

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
use super::{ContainsLandEditorSegment, ContainsPathSegments, Fn};
