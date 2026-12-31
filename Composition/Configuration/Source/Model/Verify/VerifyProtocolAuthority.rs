//! # MountainComposition::Model::Verify::VerifyProtocolAuthority: Compares `Proto/Vine.proto` against the Vine owner copy when that

// ===========================================================================
// Track model: `Lower::Track` reads the dispatcher and its domain modules and
// emits the registration table and the derived evidence into `Generated/Rest/`.
// The source stays the only authority - there is no frozen copy to go stale -
// and the directory watch means a change to any domain module re-derives it.
// ===========================================================================
// ===========================================================================
// Protocol authority: Vine owns `Proto/Vine.proto`. Mountain ships a copy as a
// bundle resource, so a copy that drifts is a second protocol definition. The
// check runs only when the sibling checkout is present, because a standalone
// Mountain checkout is a supported build and a monorepo-only invariant must not
// break it.
// ===========================================================================
/// Compares `Proto/Vine.proto` against the Vine owner copy when that
/// checkout is present.
///
/// # Errors
///
/// Returns an error when either file cannot be read or the copies differ.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Constructive::Emit::Verify::Verify_Protocol_Authority::Fn(
		Directives,
		std::path::Path::new("Proto/Vine.proto"),
		std::path::Path::new("../Vine/Proto/Vine.proto"),
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as VerifyProtocolAuthority;
use crate::{
	Model::{
		Emit::{
			EmitEditorModel::Fn as EmitEditorModel,
			EmitTrackModel::Fn as EmitTrackModel,
			Track_Model_Render::Fn as Track_Model_Render,
			Track_Model_Text::Fn as Track_Model_Text,
		},
		Header::{
			EditorModel_Header_Text::Const as EditorModel_Header_Text,
			TrackModel_Header_Text::Const as TrackModel_Header_Text,
		},
		Verify::{
			VerifyChannelMirror::Fn as VerifyChannelMirror,
			VerifyClaims::Fn as VerifyClaims,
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
