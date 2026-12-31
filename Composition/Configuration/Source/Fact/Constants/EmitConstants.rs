//! # MountainComposition::Fact::Constants::EmitConstants: Emit `Generated/Rest/Constants.rs` from Rest's constants fact.

/// Emit `Generated/Rest/Constants.rs` from Rest's constants fact.
///
/// # Errors
///
/// Returns an error when the fact is absent, cannot be read or parsed, or the
/// generated file cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch_Existing(Facts);

	Require_Fact(Path::new(Facts), "constants", File)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Text = super::Fn::Fn(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Out(File, &Text)
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as EmitConstants;
use crate::{
	Fact::Constants::{
		Facts::Const as Facts,
		File::Const as File,
		Find::Fn as Find,
		ManagedSettingsFileNameConst::Const as ManagedSettingsFileNameConst,
		ManagedSettingsPathSymbol::Const as ManagedSettingsPathSymbol,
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
