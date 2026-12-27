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
//!   unconditionally (an inert allow entry when the feature is off);
//!   per-profile projections are not emitted yet.
//! - The static allowlist is additive: Tauri's resolved ACL remains the
//!   authoritative check (denies, windows/webviews, origins and scopes).

include!("../../../Generated/Tauri/Security.rs");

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

/// Whether `Wire` is an application Tauri command wire name allowed by the
/// generated `permissions/default.toml`.
///
/// Allocation-free binary search over the compile-time sorted
/// `ALLOWED_COMMANDS` table (strict ascending is asserted at compile time).
/// Case-sensitive, matching Tauri's verbatim wire-name matching. Plugin
/// commands (`plugin:<name>|<command>`) are not part of this table.
pub fn Is_Allowed_Command(Wire:&str) -> bool {
	ALLOWED_COMMANDS.binary_search(&Wire).is_ok()
}

/// Whether `Permission` is a webview plugin permission granted by the
/// generated capability (`PERMISSIONS`, sorted at compile time).
pub fn Is_Granted_Permission(Permission:&str) -> bool {
	PERMISSIONS.binary_search(&Permission).is_ok()
}

/// The generated CSP value for `Name`, or `None` when the directive is absent.
///
/// Linear scan: the table has a handful of directives and is not required to
/// be sorted by the generator.
pub fn Csp_Directive(Name:&str) -> Option<&'static str> {
	CSP.iter()
		.find(|(Directive, _)| *Directive == Name)
		.map(|(_, Value)| *Value)
}

/// Drift comparison between the generated table and the embedded Tauri ACL/CSP.
pub mod Verify;

/// Unit tests for the static allowlist and the generated-vs-live comparison.
#[cfg(test)]
mod Test;
