//! # MountainComposition::Pipeline::Out: Write one generated file into `Generated()` through the shared Emit stage.

/// Write one generated file into `Generated()` through the shared Emit stage.
///
/// # Errors
///
/// Returns an error when the file cannot be written.
pub(crate) fn Fn(
	File:&str,

	Text:&str,
) -> Result<(), Box<dyn std::error::Error>> {

	Eliminate::Stage::Emit::Write(
		&Generated().join(File),

		Text,

		"Mountain Build",
	)
	.map(|_| ())
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.to_string().into() })
}

use crate::Pipeline::Generated::Fn as Generated;
