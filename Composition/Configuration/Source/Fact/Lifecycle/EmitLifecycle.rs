//! # MountainComposition::Fact::Lifecycle::EmitLifecycle: Emit `Generated/Rest/Lifecycle.rs` from Rest's lifecyclePhase fact.

/// Emit `Generated/Rest/Lifecycle.rs` from Rest's lifecyclePhase fact.
///
/// # Errors
///
/// Returns an error when the fact is absent, cannot be read or parsed, or the
/// generated file cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {

	Directives.Watch_Existing(Facts);

	Require_Fact(Path::new(Facts), "lifecycle", File)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Text = super::Fn::Fn(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Out(File, &Text)
}

use std::path::Path;

use Compositional::Build::Build::BuildBuild as Build;

use crate::{
	Fact::Lifecycle::{
		Facts::Const as Facts,
		File::Const as File,
	},
	Pipeline::{
		Out::Fn as Out,
		Require_Fact::Fn as Require_Fact,
	},
};
