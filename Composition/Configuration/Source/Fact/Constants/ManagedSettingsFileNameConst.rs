//! # MountainComposition::Fact::Constants::ManagedSettingsFileNameConst: The Rust const emitted from that basename.

/// The Rust const emitted from that basename.
pub(crate) const Const:&str = "ManagedSettingsFileName";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as ManagedSettingsFileNameConst;
use crate::{
	Fact::Constants::{
		EmitConstants::Fn as EmitConstants,
		Facts::Const as Facts,
		File::Const as File,
		Find::Fn as Find,
		Fn::Fn,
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
