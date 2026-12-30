//! # MountainComposition::Fact::EffectClaims::Facts: The knowledge store holding Rest's effect claim rows.

/// The knowledge store holding the typed `Store::Upstream::EffectClaim` rows.
pub(crate) const Const:&str = "../../Target/Knowledge.redb";

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use self::Const as Facts;
use crate::{
	Fact::EffectClaims::{
		EmitEffectClaims::Fn as EmitEffectClaims,
		File::Const as File,
		Fn::Fn,
		Require_Fact::Fn as Require_Fact,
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
