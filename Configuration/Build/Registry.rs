//! # Build/Registry: the generated registry tables
//!
//! ## Contract
//!
//! - `SettleExpandedRegistries(<Directives>) -> Result<(), Box<dyn
//!   std::error::Error>>`: writes every expanded-only table (commands,
//!   terminals, events, conditions, mined, consumers, schemas) into
//!   `Generated()`.
//! - `EmitRouteRegistration(<Directives>) -> Result<(), Box<dyn
//!   std::error::Error>>`: writes the route registration table into
//!   `Generated()`.
//! - `SettleRegistries(<Directives>) -> Result<(), Box<dyn
//!   std::error::Error>>`: folds, expands and folds the registry set until it
//!   settles, then writes the final files (including `Settlement.rs`) into
//!   `Generated()`.
//! - `MUST` name the store path and the `Generated` directory here; the table
//!   lists live in `Constructive::Emit` (`Table_Expanded!` / `Table!`).
//! - Refuses a registry set that does not settle (mechanism: `Result` from
//!   `Constructive::Emit`).
//!
//! ## Limits
//!
//! - An absent `Knowledge.redb` emits empty tables rather than failing the
//!   build.
//!
//! Because: one place names the store path and `Generated`, so adding a table
//! in `Constructive::Emit` is one line and this script does not change.

use super::*;

/// Write every expanded-only table into `Generated()` in one pass.
///
/// # Errors
///
/// Returns an error when the store cannot be read or a table cannot be
/// written.
pub(super) fn SettleExpandedRegistries(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	let Count = Constructive::Emit::Settle_Expanded_Registries(
		Directives,
		Knowledge,
		Some(&Dir),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	println!("Expanded registries written: {Count}");

	Ok(())
}

/// Emit the route registration into `Generated()`.
///
/// # Errors
///
/// Returns an error when the store cannot be read or the table cannot be
/// written.
pub(super) fn EmitRouteRegistration(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	Constructive::Emit::Emit_Route_Registration(
		Directives,
		Knowledge,
		Some(&Dir),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

/// Fold, expand, fold the registry set until it settles, then write the final
/// files (including `Settlement.rs`) into `Generated()`.
///
/// # Errors
///
/// Returns an error when the set does not settle, the store cannot be read,
/// or a table cannot be written.
pub(super) fn SettleRegistries(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	let Passes = Constructive::Emit::Settle_Registries(
		Directives,
		Knowledge,
		Some(&Dir),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	println!("Generated registries settled in {Passes} pass(es)");

	Ok(())
}
