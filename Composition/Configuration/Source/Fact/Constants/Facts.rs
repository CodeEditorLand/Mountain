//! # MountainComposition::Fact::Constants::Facts: The knowledge store holding Rest's reflected constant rows.

/// The knowledge store holding the typed `Store::Upstream::Constant` rows.
pub(crate) const Const:&str = "../../Target/Knowledge.redb";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as Facts;
use crate::{
	Fact::Constants::{
		EmitConstants::Fn as EmitConstants,
		File::Const as File,
		Find::Fn as Find,
		Fn::Fn,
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
