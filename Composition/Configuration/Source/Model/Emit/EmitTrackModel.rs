//! # MountainComposition::Model::Emit::EmitTrackModel: Derives the track registration table from the source tree and writes

/// Derives the track registration table from the source tree and writes
/// `Generated/Rest/TrackModel.rs`.
///
/// # Errors
///
/// Returns an error when `CARGO_MANIFEST_DIR` is unset, the derivation fails,
/// or the output cannot be written.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Cache::Run(
		Cache::TRACK_STAGE,
		std::path::Path::new("../../Target/Knowledge.redb"),
		&Generated(),
		&Cache::Track_Outputs(),
		Cache::Track_Inputs,
		Directives,
		|Directives| {
			Directives.Watch_Existing(
				"Configuration/Source/Track/Effect/CreateEffectForRequest.rs",
			);

			Directives.Watch_Existing(
				"Configuration/Source/Track/Effect/CreateEffectForRequest",
			);

			let RootDirectory =
				Hosted::Environment::Read::String("CARGO_MANIFEST_DIR")
					.ok_or_else(|| {
						std::env::VarError::NotPresent.to_string()
					})?;

			let Model = Lower::Track::Pipeline::Emit::Fn::Fn(
				std::path::Path::new(&RootDirectory),
			)
			.map_err(|Each| Each.to_string())?;

			// Every file the derivation read is a rebuild input. A derivation
			// that reads a file it does not declare is a stale model waiting
			// for a rebuild that never comes.
			for Each in &Model.Input {
				Directives.Watch_Existing(Each);
			}

			// Rewrite only when the bytes change: touching the file forces
			// every consumer to rebuild for a model that is identical.
			Out("TrackModel.rs", &Track_Model_Render(&Model))
				.map_err(|Each| Each.to_string())?;

			Ok(0)
		},
	)
	.map(|_| ())
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as EmitTrackModel;
use crate::{
	Model::{
		Cache,
		Emit::{
			EmitEditorModel::Fn as EmitEditorModel,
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
