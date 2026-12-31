//! # MountainComposition::Fact::Constants::ManagedSettingsPathSymbol: The upstream symbol whose basename names the managed-settings file.

/// The upstream symbol whose basename names the managed-settings file.
pub(crate) const Const:&str = "MANAGED_SETTINGS_MACOS_FILE_PATH";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as ManagedSettingsPathSymbol;
use crate::{
	Fact::Constants::{
		EmitConstants::Fn as EmitConstants,
		Facts::Const as Facts,
		File::Const as File,
		Find::Fn as Find,
		Fn::Fn,
		ManagedSettingsFileNameConst::Const as ManagedSettingsFileNameConst,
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
