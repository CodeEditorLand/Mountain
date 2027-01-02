//! # LibraryMountain::ExtensionManagement::Scanner::Scan::Policy::HasCustomExtensionScanPath: custom extension-root detection
//!
//! ## Contract
//!
//! - `Fn() -> bool`: returns `true` when the launch customises the extension
//!   scan roots through `--extensions-dir`/`--extensionDevelopmentPath` (CLI
//!   launch overrides) or through the `Lodge`, `Probe`, `Extend`, `Ship` or
//!   `Skip` environment keys.
//! - `MUST` read the environment keys from `Common::Probe::ExtensionScan` and
//!   split `Extend` on `Hosted::Platform::Path_List_Separator::Const`, matching
//!   `Binary::Host::Extension::ScanPathConfigure`.
//! - `MUST` treat a present `Lodge`/`Probe`/`Ship` value as a custom root even
//!   when empty: `ScanPathConfigure` still treats that value as an override
//!   (and skips the default user root for `Lodge`).
//!
//! ## Limits
//!
//! - Pure configuration predicate: does not resolve, expand or stat paths and
//!   does not decide which roots exist. `Extend` counts only when at least one
//!   trimmed segment is non-empty.
//!
//! Consumers: `ScanAndPopulateExtensions` uses this to skip the pre-baked
//! `extensions.manifest.json` cache when the cache's build-time roots cannot
//! describe this launch; the live scan then fills `ScannedExtensions` (and so
//! `CocoonInitData.json`) from the roots `ScanPathConfigure` actually
//! registered.

/// Returns true when the launch overrides or environment customise extension
/// scan roots.
pub(crate) fn Fn() -> bool {
	let Overrides = crate::CLI::LaunchOverrides::Get();

	let HasExtend = match Hosted::Environment::Read::String(
		ExtensionScan::Environment::ExtendEnvKey::Const,
	) {
		Some(Extras) => {
			Extras
				.split(Hosted::Platform::Path_List_Separator::Const)
				.any(|Candidate| !Candidate.trim().is_empty())
		},

		None => false,
	};

	Detect(
		Overrides.ProfileDirs.ExtensionsDir.is_some(),
		!Overrides.ExtensionDevelopmentPath.is_empty(),
		Hosted::Environment::Read::String(
			ExtensionScan::Environment::LodgeEnvKey::Const,
		)
		.is_some(),
		Hosted::Environment::Read::String(
			ExtensionScan::Environment::ProbeEnvKey::Const,
		)
		.is_some(),
		HasExtend,
		Hosted::Environment::Read::String(
			ExtensionScan::Environment::ShipEnvKey::Const,
		)
		.is_some(),
		ExtensionScan::Policy::IsEnabled::Fn(
			ExtensionScan::Environment::SkipEnvKey::Const,
		),
	)
}

/// Pure decision over already-resolved override signals.
fn Detect(
	HasExtensionsDirectory: bool,

	HasExtensionDevelopmentPath: bool,

	HasLodge: bool,

	HasProbe: bool,

	HasExtend: bool,

	HasShip: bool,

	SkipBuiltins: bool,
) -> bool {
	HasExtensionsDirectory
		|| HasExtensionDevelopmentPath
		|| HasLodge
		|| HasProbe
		|| HasExtend
		|| HasShip
		|| SkipBuiltins
}

#[cfg(test)]
mod Test;

use Common::Probe::ExtensionScan;
