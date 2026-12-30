//! # MountainComposition::Fact::EffectClaims::Require_Fact: Refuse a missing effectClaims fact instead of reusing a stale generated

/// Refuse a missing effectClaims fact instead of reusing a stale generated
/// module.
///
/// # Errors
///
/// Returns a message naming the absent fact when `At` is not a file.
pub fn Fn(At:&Path) -> Result<(), String> {
	crate::Pipeline::Require_Fact::Fn(
		At,
		"effect claim",
		File,
	)
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Fn as Require_Fact;
use crate::{
	Fact::EffectClaims::{
		EmitEffectClaims::Fn as EmitEffectClaims,
		Facts::Const as Facts,
		File::Const as File,
	},
	Pipeline::{
		Emit_Route_Features::Fn as Emit_Route_Features,
		Generated::Fn as Generated,
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
};
