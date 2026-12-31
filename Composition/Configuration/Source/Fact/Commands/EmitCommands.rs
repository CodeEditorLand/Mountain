//! # MountainComposition::Fact::Commands::EmitCommands: Emit `Generated/Rest/Commands.rs` from Rest's command fact.
//!
//! ## Contract
//!
//! - `Fn(Directives)`: watches the shared `Knowledge.redb` store, refuses a
//!   missing store with `Require_Fact`, renders the command registry from its
//!   typed `Command` rows through `Commands::Fn` and writes through `Out(File,
//!   &Text)` (provenance banner + write-if-changed) into
//!   `Generated/Rest/Commands.rs`.
//! - `MUST` run after the legacy registry settlement so the fact-derived table
//!   is the final writer of `Commands.rs`.
//! - Refuses a missing store, a table read/render failure or a write failure.
//!
//! ## Limits
//!
//! - It does not regenerate facts; `Facts::Ensure::Auto` runs at the start of
//!   the Mountain pipeline.

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use crate::{
	Fact::Commands::{
		Facts::Const as Facts,
		File::Const as File,
		Fn::Fn as Render,
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
};

/// Emit `Generated/Rest/Commands.rs` from Rest's command fact.
///
/// # Errors
///
/// Returns an error when the fact is absent, cannot be read or parsed, or the
/// generated file cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch_Existing(Facts);

	Require_Fact(Path::new(Facts), "commands", File)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Text = Render(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	// Same writer and producer stamp as the registry settlement, so
	// `Mountain_Source_Generated_Check`'s facts-tree emit compares identical
	// bytes; the rows are the current fact rows.
	let Dir = Generated();

	Constructive::Registry::Output::Write::Fn(File, &Text, Some(Dir.as_path()))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Ok(())
}
