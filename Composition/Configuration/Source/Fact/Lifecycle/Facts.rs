//! # MountainComposition::Fact::Lifecycle::Facts: The knowledge store holding Rest's lifecycle phase rows.

/// The knowledge store holding the typed `Store::Upstream::LifecyclePhase`
/// rows.
pub(crate) const Const:&str = "../../Target/Knowledge.redb";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as Facts;
use crate::{
	Fact::Lifecycle::{
		EmitLifecycle::Fn as EmitLifecycle,
		File::Const as File,
		Find::Fn as Find,
		Fn::Fn,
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
