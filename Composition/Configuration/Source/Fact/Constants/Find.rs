//! # MountainComposition::Fact::Constants::Find: Find one selected symbol in the parsed fact rows.

/// Find one selected symbol in the parsed fact rows.
pub(crate) fn Fn<'a>(
	Parsed:&'a [Store::Upstream::Constant::Type],

	Symbol:&str,

	At:&Path,
) -> Result<&'a Store::Upstream::Constant::Type, String> {
	Parsed.iter().find(|Each| Each.Name == Symbol).ok_or_else(|| {
		format!("{}: {Symbol} is not in the constants fact", At.display())
	})
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Find;
use crate::{
	Fact::Constants::{
		EmitConstants::Fn as EmitConstants,
		Facts::Const as Facts,
		File::Const as File,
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
