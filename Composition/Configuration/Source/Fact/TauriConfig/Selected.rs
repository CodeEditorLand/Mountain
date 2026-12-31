//! # MountainComposition::Fact::TauriConfig::Selected: The selected dotted key and the Rust const name it is emitted as.

/// The selected dotted key and the Rust const name it is emitted as.
pub(crate) const Const:&[(&str, &str)] = &[
	("identifier", "Identifier"),
	("productName", "ProductName"),
	("version", "Version"),
	("bundle.externalBin[0]", "ExternalBinNode"),
];

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as Selected;
use crate::{
	Fact::TauriConfig::{
		EmitTauriConfig::Fn as EmitTauriConfig,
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
