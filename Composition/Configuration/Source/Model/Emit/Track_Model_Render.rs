//! # MountainComposition::Model::Emit::Track_Model_Render: Render the generated `TrackModel.rs` text for one lowered model: the

/// Render the generated `TrackModel.rs` text for one lowered model: the
/// documented `TrackModel.md` header followed by the lowered model and a final
/// newline.
pub(crate) fn Fn(
	Model:&Lower::Track::Pipeline::Emit::Struct::PipelineEmit,
) -> String {
	let Header = Store::Build::Emit::Header_Asset::Fn(TrackModel_Header_Text);

	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	Out.Text(&Header).Text(&Model.Text).Line("");

	Out.Finish()
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as Track_Model_Render;
use crate::{
	Model::{
		Emit::{
			EmitEditorModel::Fn as EmitEditorModel,
			EmitTrackModel::Fn as EmitTrackModel,
			Track_Model_Text::Fn as Track_Model_Text,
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
