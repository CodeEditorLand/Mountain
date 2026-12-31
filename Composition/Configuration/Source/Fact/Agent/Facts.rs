//! # MountainComposition::Fact::Agent::Facts: The knowledge store holding Rest's prompt location rows.

/// The knowledge store holding the typed `Store::Upstream::PromptLocation`
/// rows.
pub(crate) const Const:&str = "../../Target/Knowledge.redb";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as Facts;
use crate::{
	Fact::Agent::{
		EmitAgentDirectories::Fn as EmitAgentDirectories,
		File::Const as File,
		Fn::Fn,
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
