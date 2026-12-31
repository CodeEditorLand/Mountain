//! # MountainComposition::Registry::SettleExpandedRegistries: Write every expanded-only table into `Generated()` in one pass.

/// Write every expanded-only table into `Generated()` in one pass.
///
/// # Errors
///
/// Returns an error when the store cannot be read or a table cannot be
/// written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	let Knowledge = std::path::Path::new("../../Target/Knowledge.redb");

	if !::Generator::Fact::Legacy::Fn() || !Knowledge.is_file() {
		println!(
			"note: registry store absent or legacy disabled ({}); keeping \
			 existing Generated tables",
			Knowledge.display()
		);

		return Ok(());
	}

	let Dir = Generated();

	let Outputs = Reactor::Expanded_Outputs();

	let Count = Reactor::Run(
		"settle-expanded",
		Knowledge,
		&Dir,
		&Outputs,
		Directives,
		|Directives| {
			Constructive::Emit::Settle::Settle_Expanded_Registries::Fn(
				Directives,
				Knowledge,
				Some(&Dir),
			)
		},
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	println!("Expanded registries written: {Count}");

	Ok(())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use super::SettleRegistries::Reactor;
use self::Fn as SettleExpandedRegistries;
use crate::{
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Registry::SettleRegistries::Fn as SettleRegistries,
};
