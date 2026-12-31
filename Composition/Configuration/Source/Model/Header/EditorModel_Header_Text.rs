//! # MountainComposition::Model::Header::EditorModel_Header_Text: The documented header of the generated `EditorModel.rs`; prose lives in the

/// The documented header of the generated `EditorModel.rs`; prose lives in the
/// sibling `EditorModel.md` asset.
pub(crate) const Const:&str = include_str!("EditorModel.md");

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Const as EditorModel_Header_Text;
use crate::{
	Fn,
	Model::{
		Emit::{
			EmitEditorModel::Fn as EmitEditorModel,
			EmitTrackModel::Fn as EmitTrackModel,
			Track_Model_Render::Fn as Track_Model_Render,
			Track_Model_Text::Fn as Track_Model_Text,
		},
		Header::TrackModel_Header_Text::Const as TrackModel_Header_Text,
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
