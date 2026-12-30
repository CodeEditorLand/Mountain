//! # MountainComposition::Fact::MainThreadOwnership::EmitMainThreadOwnership: Emit `Generated/Rest/MainThreadOwnership.rs` from the derived MainThreadProtocol rows.

/// Emit `Generated/Rest/MainThreadOwnership.rs` from the derived
/// MainThreadProtocol rows.
///
/// # Errors
///
/// Returns an error when the knowledge store is absent, the derived rows cannot
/// be read or lack explicit ownership fields, or the generated file cannot be
/// written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch_Existing(Facts);

	Require_Fact(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	let Text = super::Fn::Fn(Path::new(Facts))
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	Out(File, &Text)
}

use std::path::Path;

use Compositional::Build::Build::Struct as Build;

use self::Fn as EmitMainThreadOwnership;
use crate::{
	Fact::MainThreadOwnership::{
		Facts::Const as Facts,
		File::Const as File,
		Require_Fact::Fn as Require_Fact,
	},
	Pipeline::Out::Fn as Out,
};
