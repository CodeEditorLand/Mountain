//! # Build/Registry: the generated registry tables
//!
//! ## What this is
//!
//! The generated tables Mountain's build script writes into
//! `Configuration/Source/Generated` from the rows stored in `Knowledge.redb`:
//! the expanded-only tables (`SettleExpandedRegistries`: commands, terminals,
//! events, conditions, mined, consumers, schemas), routes
//! (`EmitRouteRegistration`) and the settled registry set (`SettleRegistries`:
//! services, boundaries, channels, proxies, extension points, state families,
//! menus, hosts, capabilities, extensions, keybindings, requirements, hooks,
//! compositions, selections, rails, subscriptions, connections, freezes,
//! locks, views, concepts, columns, filters, listeners, and the settlement
//! receipt).
//!
//! ## Why it exists
//!
//! One place names the store path and the `Generated` directory. The table
//! lists live in `::Constructive::Emit` (`Table_Expanded!` / `Table!`), so
//! adding a table there is one line and the build script does not change.
//!
//! ## What it refuses
//!
//! - A missing store: an absent `Knowledge.redb` emits empty tables rather than
//!   failing the build.
//! - A registry set that does not settle in the fold/expand loop: the build
//!   script fails with the file and the mismatch.

use super::*;

/// Write every expanded-only table into `Generated()` in one pass.
pub(super) fn SettleExpandedRegistries(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	let Count = ::Constructive::Emit::Settle_Expanded_Registries(
		Directives,
		Knowledge,
		Some(&Dir),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	println!("Expanded registries written: {Count}");

	Ok(())
}

/// Emit the route registration into `Generated()`.
pub(super) fn EmitRouteRegistration(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	::Constructive::Emit::Emit_Route_Registration(
		Directives,
		Knowledge,
		Some(&Dir),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

/// Fold, expand, fold the registry set until it settles, then write the final
/// files (including `Settlement.rs`) into `Generated()`.
pub(super) fn SettleRegistries(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	let Passes = ::Constructive::Emit::Settle_Registries(
		Directives,
		Knowledge,
		Some(&Dir),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	println!("Generated registries settled in {Passes} pass(es)");

	Ok(())
}
