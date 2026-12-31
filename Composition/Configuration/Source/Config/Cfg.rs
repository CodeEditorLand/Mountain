//! # MountainComposition::Config::Cfg: Emits cfg flags from the store into `Directives`.

/// Emits cfg flags from the store into `Directives`.
///
/// # Errors
///
/// Returns an error when the store cannot be read or a cfg directive cannot
/// be parsed.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Constructive::Emit::Cfg::Emit_Cfg_Flags::Fn(
		Directives,
		std::path::Path::new("../../Target/Knowledge.redb"),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use crate::Pipeline::{
	Generated::Fn as Generated,
	Out::Fn as Out,
	Require_Fact::Fn as Require_Fact,
	SourceGeneratedRoot::Const as SourceGeneratedRoot,
};
