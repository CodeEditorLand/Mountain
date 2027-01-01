//! # LibraryMountain::Environment::Core::Utility::PathSecurity::IsRegisteredExtensionScanPath: registered extension-root trust check
//!
//! ## Contract
//!
//! - `Fn(<ApplicationState>, <PathToCheck>) -> bool`: true when the path lies
//!   under any extension root registered by `ScanPathConfigure`
//!   (`ExtensionScanPaths`).
//! - `MUST` compare both the raw and canonicalised path against both the raw
//!   and canonicalised registered roots, so Windows verbatim prefixes and slash
//!   styles do not hide a match.
//!
//! ## Limits
//!
//! - Trusts the configured scan roots only; does not resolve symlinks beyond
//!   best-effort canonicalisation and does not broaden the workspace sandbox
//!   for any other path.
//!
//! Because: `ScanPathConfigure` can register portable built-in roots and
//! launch-custom roots (`Lodge`/`--extensions-dir`, `Probe`/
//! `--extensionDevelopmentPath`, `Extend`). The live extension scanner reads
//! through `PathSecurity`; without trusting the registered roots the read is
//! rejected as outside the workspace and the scan silently returns zero
//! extensions.

/// Returns true when `PathToCheck` lies under a registered extension scan root.
pub(crate) fn Fn(
	ApplicationState:&ApplicationState,

	PathToCheck:&Path,
) -> bool {

	let Candidate = Cache::PathCanon::Canonicalize::Fn(PathToCheck)
		.unwrap_or_else(|_| PathToCheck.to_path_buf());

	let ScanPaths = ApplicationState.Extension.Registry.GetExtensionScanPaths();

	ScanPaths.iter().filter(|Root| !Root.as_os_str().is_empty()).any(|Root| {
		let ResolvedRoot = Cache::PathCanon::Canonicalize::Fn(Root)
			.unwrap_or_else(|_| Root.clone());

		Candidate.starts_with(&ResolvedRoot)

			|| Candidate.starts_with(Root)

			|| PathToCheck.starts_with(&ResolvedRoot)

			|| PathToCheck.starts_with(Root)
	})
}

use std::path::Path;

use crate::ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState;
