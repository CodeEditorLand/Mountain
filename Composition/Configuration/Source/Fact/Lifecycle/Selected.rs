//! # MountainComposition::Fact::Lifecycle::Selected: The selected upstream phase symbols, in declaration order.

/// The selected upstream phase symbols, in declaration order.
pub(crate) const Const:&[&str] =
	&["Starting", "Ready", "Restored", "Eventually"];

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as Selected;
use crate::{
	Fact::Lifecycle::{
		EmitLifecycle::Fn as EmitLifecycle,
		Facts::Const as Facts,
		File::Const as File,
		Find::Fn as Find,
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
