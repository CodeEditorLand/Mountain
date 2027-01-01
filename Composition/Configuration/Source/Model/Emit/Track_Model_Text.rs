//! # MountainComposition::Model::Emit::Track_Model_Text: Render the generated `TrackModel.rs` text from one Mountain root.

/// Render the generated `TrackModel.rs` text from one Mountain root.
///
/// # Errors
///
/// Returns the derivation message when `Lower::Track::Pipeline::Emit::Fn::Fn`
/// refuses the source tree.
pub fn Fn(Root:&Path) -> Result<String, String> {

	let Model = Lower::Track::Pipeline::Emit::Fn::Fn(Root)?;

	Ok(Track_Model_Render(&Model))
}

use std::path::Path;

use crate::Model::Emit::Track_Model_Render::Fn as Track_Model_Render;
