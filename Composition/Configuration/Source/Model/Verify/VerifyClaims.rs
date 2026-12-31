//! # MountainComposition::Model::Verify::VerifyClaims: Refuses when a `Mountain` claim in `Knowledge.redb` is not ready.

// ===========================================================================
// Claims: Mountain waits for Sky/Pages. The build polls the store when it is
// present and refuses naming the missing artefact, so a Mountain build cannot
// silently run on a tree Sky has not published yet.
// ===========================================================================
/// Refuses when a `Mountain` claim in `Knowledge.redb` is not ready.
///
/// # Errors
///
/// Returns an error naming the waiting artefacts when a claim is not ready;
/// an absent store skips the check.
pub(crate) fn Fn() -> Result<(), Box<dyn std::error::Error>> {
	if !::Generator::Fact::Legacy::Fn() {
		println!("cargo:warning=store legacy disabled; claim check skipped");

		return Ok(());
	}

	Constructive::Emit::Verify::Verify_Claims::Fn(std::path::Path::new(
		"../../Target/Knowledge.redb",
	))
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as VerifyClaims;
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
