//! # MountainComposition::Registry::SettleRegistries: Fold, expand, fold the registry set until it settles, then write the final

/// Fold, expand, fold the registry set until it settles, then write the final
/// files (including `Settlement.rs`) into `Generated()`.
///
/// # Errors
///
/// Returns an error when the set does not settle, the store cannot be read,
/// or a table cannot be written.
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

	let Outputs = Reactor::Settle_Outputs();

	let Passes = Reactor::Run(
		"settle",

		Knowledge,

		&Dir,

		&Outputs,

		Directives,

		|Directives| {
			Constructive::Emit::Settle::Settle_Registries::Fn(
				Directives,

				Knowledge,

				Some(&Dir),
			)
		},
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	println!("Generated registries settled in {Passes} pass(es)");

	Ok(())
}

pub(crate) mod Reactor;

use Compositional::Build::Build::BuildBuild as Build;

use crate::Pipeline::Generated::Fn as Generated;
