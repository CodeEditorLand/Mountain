//! # MountainComposition::Fact::Commands::Facts: The shared store holding the command fact Rest publishes.

/// The shared store holding the command fact Rest publishes, relative to the
/// Mountain root.
pub(crate) const Const:&str = "../../Target/Knowledge.redb";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as Facts;
use crate::{
	Fact::Commands::{
		EmitCommands::Fn as EmitCommands,
		File::Const as File,
		Fn::Fn as Render,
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
