//! # MountainComposition::Fact::TauriConfig::Find: Find one selected key in the parsed fact rows.

/// Find one selected key in the parsed fact rows.
pub(crate) fn Fn<'a>(
	Parsed:&'a [Common::TauriConfig::Row::Row],

	Key:&str,

	At:&Path,
) -> Result<&'a Common::TauriConfig::Row::Row, String> {
	Parsed.iter().find(|Each| Each.Key == Key).ok_or_else(|| {
		format!("{}: {Key} is not in the Tauri config fact", At.display())
	})
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Find;
use crate::{
	Fact::TauriConfig::{
		EmitTauriConfig::Fn as EmitTauriConfig,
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
