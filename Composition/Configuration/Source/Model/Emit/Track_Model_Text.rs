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

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Track_Model_Text;
use crate::{
	Model::{
		Emit::{
			EmitEditorModel::Fn as EmitEditorModel,
			EmitTrackModel::Fn as EmitTrackModel,
			Track_Model_Render::Fn as Track_Model_Render,
		},
		Header::{
			EditorModel_Header_Text::Const as EditorModel_Header_Text,
			TrackModel_Header_Text::Const as TrackModel_Header_Text,
		},
		Verify::{
			VerifyChannelMirror::Fn as VerifyChannelMirror,
			VerifyClaims::Fn as VerifyClaims,
			VerifyProtocolAuthority::Fn as VerifyProtocolAuthority,
		},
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
