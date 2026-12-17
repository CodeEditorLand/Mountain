//! # Build/Cfg: cfg-flag emitter
//!
//! ## What this is
//!
//! Resolves the active rails from `Knowledge.redb`, derives the cfg flags
//! through the store query, and folds the parsed check-cfg/cfg directives
//! into the build record.
//!
//! ## What it refuses
//!
//! - A missing store: an absent `Knowledge.redb` emits no cfg flags rather
//!   than failing the build.
//! - A malformed directive: parsing fails before any directive is recorded.

use super::*;

pub(super) fn EmitCfgFlags(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	// cfg comes from the rails in Knowledge.redb, read read-only (SingleWriter
	// mode).
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	Directives.Watch(&Knowledge.to_string_lossy());

	if !Knowledge.is_file() {
		return Ok(());
	}

	let Rails = Store::Rail::Read(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Subscriptions = Store::Subscription::Read(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// Resolve the rails from the active selection at build time: the stored
	// rows are a cache, the selection is the input.
	let Active = Store::Selection::Active(Knowledge)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Capabilities = M!(Store::Capability::Read(Knowledge) |> Default);

	let Compositions = M!(Store::Composition::Read(Knowledge) |> Default);

	let Routes = M!(Store::Route::Read(Knowledge) |> Default);

	let Rails = Store::Rail::Reduce(
		&Capabilities,
		&Compositions,
		&Routes,
		&Active.Composition,
		&Rails,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?
	.0;

	// The flags are a function of the rows, so the question is a tracked query
	// in the store's graph rather than two reads and a call here. The capture
	// is the input; `Emit::Cfg_Flags_From` stays the one implementation.
	let Database = Store::Query::Database::Store::default();

	let Input = Store::Query::Tables::Struct::new(
		&Database,
		Rails,
		Subscriptions,
		Vec::new(),
	);

	let CfgText = Store::Query::Cfg::Fn(&Database, Input);

	// Parse each cfg directive form into its set, then merge the sets into
	// the build record.
	let (Checks, Values) = Backplane::Cfg::Cfg::Parse_Directives(&CfgText)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	for Name in Checks.Names() {
		Directives.Check(Name);
	}

	Directives.From_Cfg(&Values);

	Ok(())
}
