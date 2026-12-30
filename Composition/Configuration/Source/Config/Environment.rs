//! # MountainComposition::Config::Environment: Emits the resolved environment rows as build directives and writes

/// Emits the resolved environment rows as build directives and writes
/// `Generated/Rest/Environment.rs`.
///
/// # Errors
///
/// Returns an error when the generated file cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,

	Environment:&bbtree::unsync::BBTreeMap<String, String>,

	Discovered:&BBTreeSet<String>,
) -> Result<(), Box<dyn std::error::Error>> {
	Out(
		"Environment.rs",
		&Compositional::Environment::Prewarm::Prewarm::Fn(
			Directives,
			Environment,
			Discovered,
		),
	)?;

	Ok(())
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeSet;
use Compositional::Build::Build::Struct as Build;

use crate::Pipeline::{
	Generated::Fn as Generated,
	Out::Fn as Out,
	Require_Fact::Fn as Require_Fact,
	SourceGeneratedRoot::Const as SourceGeneratedRoot,
};
