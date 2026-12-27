//! # LibraryMountain::Tables::TauriSecurity: generated Tauri capability facts compiled into the binary
//!
//! ## Contract
//!
//! - `CAPABILITY_IDENTIFIER`, `PERMISSIONS`, `ALLOWED_COMMANDS` and `CSP`:
//!   typed constants `include!`d from
//!   `Configuration/Generated/Tauri/Security.rs`.
//! - Compile-time assertions below require every table to be non-empty, so a
//!   broken regeneration fails the build in every profile instead of shipping
//!   an empty ACL/CSP view;
//!   `Binary::Initialize::StateBuild::ValidateCapabilities` additionally checks
//!   the ordering/shape invariants at runtime.
//! - `MUST NOT` edit the included file by hand: `cargo run -q -p Maintain --
//!   Tools TauriSurface Generate` regenerates it from `TauriSecurity.json`,
//!   `generate_handler!` registrations and `app.security.csp`; `cargo run -q -p
//!   Maintain -- Tools TauriSurface Verify` checks freshness.
//!
//! ## Limits
//!
//! - The table is derived from the tracked `tauri.conf.json` CSP; a build-time
//!   `--config` override that changes CSP is not reflected in this const.
//! - Nothing here dispatches: it is the compile-time view of the generated ACL
//!   and CSP facts for Mountain consumers.

include!("../../../Generated/Tauri/Security.rs");

// Always evaluated by rustc in every profile (no runtime cost): an empty
// generated capability/permission/command/CSP table must fail the build, not
// silently disable the generated Tauri security view.
const _:() = {
	assert!(!CAPABILITY_IDENTIFIER.is_empty());
	assert!(!PERMISSIONS.is_empty());
	assert!(!ALLOWED_COMMANDS.is_empty());
	assert!(!CSP.is_empty());
};
