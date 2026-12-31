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

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as EmitLifecycle;
use crate::{
	Fact::Lifecycle::{
		Facts::Const as Facts,
		File::Const as File,
		Find::Fn as Find,
		Selected::Const as Selected,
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
