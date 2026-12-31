//! # MountainComposition::Fact::Lifecycle::Find: Find one selected symbol in the parsed fact rows.

/// Find one selected symbol in the parsed fact rows.
pub(crate) fn Fn<'a>(
	Parsed:&'a [Common::LifecyclePhase::Row::Row],

	Symbol:&str,

	At:&Path,
) -> Result<&'a Common::LifecyclePhase::Row::Row, String> {
	Parsed.iter().find(|Each| Each.Name == Symbol).ok_or_else(|| {
		format!("{}: {Symbol} is not in the lifecyclePhase fact", At.display())
	})
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Find;
use crate::{
	Fact::Lifecycle::{
		EmitLifecycle::Fn as EmitLifecycle,
		Facts::Const as Facts,
		File::Const as File,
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
