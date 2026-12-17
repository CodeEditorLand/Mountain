//! # Build/Registry: command, route and terminal registry emitters
//!
//! ## What this is
//!
//! The generated registry tables Mountain's build script writes into
//! `Configuration/Source/Generated` from the rows stored in `Knowledge.redb`:
//! routes (`EmitRouteRegistration`) and the settled registry set
//! (`SettleRegistries`: commands, terminals, services, boundaries, channels,
//! proxies, extension points, state families, menus, and the settlement
//! receipt).
//!
//! ## Why it exists
//!
//! One place names the store path and the `Generated` directory; the macro
//! `Emit_Step!` turns each `::Build::Emit` writer into a build-script step so a
//! new registry is one line, not a copied function body.
//!
//! ## What it refuses
//!
//! - A missing store: an absent `Knowledge.redb` emits an empty registry rather
//!   than failing the build.
//! - A registry set that does not settle in the fold/expand loop: the build
//!   script fails with the file and the mismatch.

use super::*;

/// Declare an `Emit<Step>` build-script step: read
/// `../../Target/Knowledge.redb` and write into `Generated()`.
macro_rules! Emit_Step {
	($Name:ident, $Emit:ident) => {
		pub(super) fn $Name(
			Directives:&mut Build,
		) -> Result<(), Box<dyn std::error::Error>> {
			let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

			let Dir = Generated();

			::Build::Emit::$Emit(Directives, Knowledge, Some(&Dir))
				.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
		}
	};
}

Emit_Step!(EmitRouteRegistration, Emit_Route_Registration);

Emit_Step!(EmitCommandRegistry, Emit_Command_Registry);

Emit_Step!(EmitTerminals, Emit_Terminals);

Emit_Step!(EmitEventRegistry, Emit_Event_Registry);

Emit_Step!(EmitConditionRegistry, Emit_Condition_Registry);

Emit_Step!(EmitMinedRegistry, Emit_Mined_Registry);

Emit_Step!(EmitConsumerRegistry, Emit_Consumer_Registry);

Emit_Step!(EmitSchemaRegistry, Emit_Schema_Registry);

/// Fold, expand, fold the registry set until it settles, then write the final
/// files (including `Settlement.rs`) into `Generated()`.
pub(super) fn SettleRegistries(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	let Dir = Generated();

	let Passes =
		::Build::Emit::Settle_Registries(Directives, Knowledge, Some(&Dir))
			.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	println!("Generated registries settled in {Passes} pass(es)");

	Ok(())
}
