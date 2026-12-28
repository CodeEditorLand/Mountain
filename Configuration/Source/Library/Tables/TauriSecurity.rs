//! # LibraryMountain::Tables::TauriSecurity: generated Tauri capability facts compiled into the binary
//!
//! ## Contract
//!
//! - `CAPABILITY_IDENTIFIER`, `PERMISSIONS`, `ALLOWED_COMMANDS` and `CSP`:
//!   typed constants `include!`d from
//!   `Configuration/Generated/Tauri/Security.rs`.
//! - Compile-time assertions below require every table to be non-empty and the
//!   two allowlists to be strictly ascending, so a broken regeneration fails
//!   the build in every profile instead of shipping an empty, unsorted or
//!   duplicate-bearing ACL/CSP view. The sorted invariant is what makes
//!   `Is_Allowed_Command` and `Is_Granted_Permission` allocation-free binary
//!   searches.
//! - `Is_Allowed_Command(Wire)` is the static application-command allowlist
//!   used by the Mountain invoke gate
//!   (`Binary/Main/Entry/TauriInvokeGate::Fn`); `Is_Granted_Permission` and
//!   `Csp_Directive` expose the generated permission/CSP facts to consumers.
//! - Both allowlist checks are thin adapters over the single authorization
//!   evaluator (`Hosted::Authorization::Permits`): `Authorization_Policy`
//!   snapshots the active generated command and permission tables, and the
//!   evaluator owns the allow/deny rule and the audit reason.
//! - `Verify::Commands` / `Verify::Csp` compare the generated table with the
//!   ACL/CSP Tauri actually embedded for the active feature/profile build;
//!   `Binary/Main/Entry/TauriSecurity::Fn` runs that comparison at startup.
//! - `Binary::Initialize::StateBuild::ValidateCapabilities` additionally checks
//!   the ordering/shape invariants at runtime.
//! - `MUST NOT` edit the included file by hand: `cargo run -q -p Maintain --
//!   Tools TauriSurface Generate` regenerates it from `TauriSecurity.json`,
//!   `generate_handler!` registrations and `app.security.csp`; `cargo run -q -p
//!   Maintain -- Tools TauriSurface Verify` checks freshness.
//!
//! ## Limits
//!
//! - The table is derived from the tracked `tauri.conf.json` CSP; a build-time
//!   `--config` override that changes CSP is not reflected in this const. The
//!   startup drift check reports that difference instead of hiding it.
//! - `ALLOWED_COMMANDS` lists `#[cfg(feature = ...)]`-gated handlers
//!   unconditionally (an inert allow entry when the feature is off). The opt-in
//!   `TauriProfileACL` Cargo feature (default off) selects the compiled
//!   `LandBundleProfile` row of the generated per-profile table
//!   (`Configuration/Generated/Tauri/SecurityProfiles.rs`) instead, so the
//!   static gate, permission lookup and startup drift check use that profile's
//!   least-privilege surface. Without the feature (or when the build has no
//!   baked profile name) the aggregate table above is used unchanged.
//! - The static allowlist is additive: Tauri's resolved ACL remains the
//!   authoritative check (denies, windows/webviews, origins and scopes).

include!("../../../Generated/Tauri/Security.rs");

/// Generated per-profile projection table
/// (`Configuration/Generated/Tauri/SecurityProfiles.rs`): deduplicated
/// `SecuritySurface` rows, one `ProfileSecurity` row per resolved Land
/// profile, and `For_Profile`/`Row_For_Profile` lookups.
///
/// Only compiled under the opt-in `TauriProfileACL` feature, so the default
/// build does not depend on the generated profile table existing.
#[cfg(feature = "TauriProfileACL")]
pub mod Profiles {
	include!("../../../Generated/Tauri/SecurityProfiles.rs");
}

/// The profile name the build script baked from `LandBundleProfile`.
#[cfg(feature = "TauriProfileACL")]
fn Active_Profile_Name() -> Option<&'static str> {

	option_env!("LandBundleProfile")
}

/// The generated row of the compiled profile, when the opt-in
/// `TauriProfileACL` feature is enabled and `LandBundleProfile` names one.
#[cfg(feature = "TauriProfileACL")]
fn Active_Profile_Row() -> Option<&'static Profiles::ProfileSecurity> {

	Active_Profile_Name().and_then(Profiles::Row_For_Profile)
}

/// The profile-exact surface selected for this build under
/// `TauriProfileACL`; `None` when the aggregate table applies.
#[cfg(feature = "TauriProfileACL")]
pub fn Active_Surface() -> Option<&'static Profiles::SecuritySurface> {

	Active_Profile_Row().and_then(|Row| Profiles::SURFACES.get(Row.Surface))
}

/// The capability identifier of the active surface.
#[cfg(feature = "TauriProfileACL")]
pub fn Active_Capability_Identifier() -> &'static str {

	Active_Profile_Row()
		.map(|Row| Row.CapabilityIdentifier)
		.unwrap_or(CAPABILITY_IDENTIFIER)
}

/// The capability identifier of the active surface.
#[cfg(not(feature = "TauriProfileACL"))]
pub fn Active_Capability_Identifier() -> &'static str { CAPABILITY_IDENTIFIER }

/// The allow-list the static invoke gate enforces: the profile-exact surface
/// under `TauriProfileACL`, the aggregate `ALLOWED_COMMANDS` otherwise.
#[cfg(feature = "TauriProfileACL")]
pub fn Active_Allowed_Commands() -> &'static [&'static str] {

	Active_Surface()
		.map(|Surface| Surface.AllowedCommands)
		.unwrap_or(ALLOWED_COMMANDS)
}

/// The allow-list the static invoke gate enforces: the profile-exact surface
/// under `TauriProfileACL`, the aggregate `ALLOWED_COMMANDS` otherwise.
#[cfg(not(feature = "TauriProfileACL"))]
pub fn Active_Allowed_Commands() -> &'static [&'static str] { ALLOWED_COMMANDS }

/// The permissions granted by the active surface.
#[cfg(feature = "TauriProfileACL")]
pub fn Active_Permissions() -> &'static [&'static str] {

	Active_Surface().map(|Surface| Surface.Permissions).unwrap_or(PERMISSIONS)
}

/// The permissions granted by the active surface.
#[cfg(not(feature = "TauriProfileACL"))]
pub fn Active_Permissions() -> &'static [&'static str] { PERMISSIONS }

/// The CSP directives of the active surface.
#[cfg(feature = "TauriProfileACL")]
pub fn Active_Csp() -> &'static [(&'static str, &'static str)] {

	Active_Surface().map(|Surface| Surface.Csp).unwrap_or(CSP)
}

/// The CSP directives of the active surface.
#[cfg(not(feature = "TauriProfileACL"))]
pub fn Active_Csp() -> &'static [(&'static str, &'static str)] { CSP }

/// Whether every adjacent pair in `Table` is strictly ascending by byte order,
/// the same ordering `str`'s `Ord` and slice binary search use.
///
/// `const fn` so the sorted invariant is checked by rustc in every profile at
/// no runtime cost.
const fn Is_Strictly_Ascending(Table:&[&str]) -> bool {

	let mut Index = 1usize;

	while Index < Table.len() {
		let Previous = Table[Index - 1].as_bytes();

		let Current = Table[Index].as_bytes();

		let Shared = if Previous.len() < Current.len() {
			Previous.len()
		} else {
			Current.len()
		};

		let mut Byte = 0usize;

		let mut Less = false;

		let mut Equal = true;

		while Byte < Shared {
			if Previous[Byte] != Current[Byte] {
				Less = Previous[Byte] < Current[Byte];

				Equal = false;

				break;
			}

			Byte += 1;
		}

		let Strictly_Less =
			if Equal { Previous.len() < Current.len() } else { Less };

		if !Strictly_Less {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether every CSP directive name in `Table` is non-empty.
const fn Csp_Names_Are_Non_Empty(Table:&[(&str, &str)]) -> bool {

	let mut Index = 0usize;

	while Index < Table.len() {
		if Table[Index].0.is_empty() {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether every generated profile surface is non-empty, sorted and unique.
#[cfg(feature = "TauriProfileACL")]
const fn Profile_Surfaces_Are_Well_Formed() -> bool {

	let mut Index = 0usize;

	while Index < Profiles::SURFACES.len() {
		let Surface = Profiles::SURFACES[Index];

		if Surface.AllowedCommands.is_empty()

			|| Surface.Permissions.is_empty()

			|| Surface.Csp.is_empty()

		{
			return false;
		}

		if !Is_Strictly_Ascending(Surface.AllowedCommands)

			|| !Is_Strictly_Ascending(Surface.Permissions)

			|| !Csp_Names_Are_Non_Empty(Surface.Csp)

		{
			return false;
		}

		Index += 1;
	}

	true
}

// Always evaluated by rustc in every profile (no runtime cost): an empty,
// unsorted or duplicate-bearing generated capability/permission/command/CSP
// table must fail the build, not silently disable or weaken the generated
// Tauri security view.
const _:() = {

	assert!(!CAPABILITY_IDENTIFIER.is_empty());

	assert!(!PERMISSIONS.is_empty());

	assert!(!ALLOWED_COMMANDS.is_empty());

	assert!(!CSP.is_empty());

	assert!(Is_Strictly_Ascending(ALLOWED_COMMANDS));

	assert!(Is_Strictly_Ascending(PERMISSIONS));

	assert!(Csp_Names_Are_Non_Empty(CSP));
};

// Under the opt-in `TauriProfileACL` feature the generated profile table is
// also proven non-empty and well-formed at compile time, in every profile.
#[cfg(feature = "TauriProfileACL")]
const _:() = {

	assert!(!Profiles::PROFILES.is_empty());

	assert!(!Profiles::SURFACES.is_empty());

	assert!(Profiles::PROFILE_COUNT == Profiles::PROFILES.len());

	assert!(Profiles::SURFACE_COUNT == Profiles::SURFACES.len());

	assert!(Profile_Surfaces_Are_Well_Formed());
};

/// The authorization policy snapshot for the active generated Tauri surface:
/// the active command allowlist and plugin permission grants.
pub fn Authorization_Policy() -> Hosted::Authorization::Policy<'static> {

	Hosted::Authorization::Policy {
		TauriAllowedCommands:Active_Allowed_Commands(),

		TauriGrantedPermissions:Active_Permissions(),

		..Default::default()
	}
}

/// Whether `Wire` is an application Tauri command wire name allowed by the
/// generated `permissions/default.toml`.
///
/// Delegates to `Hosted::Authorization::Permits` over the compile-time sorted
/// `ALLOWED_COMMANDS` table (strict ascending is asserted at compile time), so
/// the evaluator owns the decision and its denial reason. Case-sensitive,
/// matching Tauri's verbatim wire-name matching. Plugin commands
/// (`plugin:<name>|<command>`) are not part of this table.
pub fn Is_Allowed_Command(Wire:&str) -> bool {

	Hosted::Authorization::Permits(
		&[Hosted::Authorization::Requirement::TauriCommand(Wire)],

		&Authorization_Policy(),
	)
}

/// Whether `Permission` is a webview plugin permission granted by the
/// generated capability (`PERMISSIONS`, sorted at compile time).
///
/// Delegates to `Hosted::Authorization::Permits` for the allow/deny rule.
pub fn Is_Granted_Permission(Permission:&str) -> bool {

	Hosted::Authorization::Permits(
		&[Hosted::Authorization::Requirement::TauriPermission(Permission)],

		&Authorization_Policy(),
	)
}

/// The generated CSP value for `Name`, or `None` when the directive is absent.
///
/// Linear scan: the table has a handful of directives and is not required to
/// be sorted by the generator.
pub fn Csp_Directive(Name:&str) -> Option<&'static str> {

	Active_Csp()
		.iter()
		.find(|(Directive, _)| *Directive == Name)
		.map(|(_, Value)| *Value)
}

/// Drift comparison between the generated table and the embedded Tauri ACL/CSP.
#[path = "TauriSecurity/Verify.rs"]
pub mod Verify;

/// Unit tests for the static allowlist and the generated-vs-live comparison.
#[cfg(test)]
#[path = "TauriSecurity/Test.rs"]
mod Test;
