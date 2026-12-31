//! # MountainComposition::Model::Verify::VerifyChannelMirror: Verifies the generated `ChannelRouteMap.ts` mirror agrees with Common's

/// Verifies the generated `ChannelRouteMap.ts` mirror agrees with Common's
/// `Route` table (`Alias`, `Predicate`, `Tier`).
///
/// # Errors
///
/// Returns an error naming the mirror when its bytes differ from what
/// `DeriveChannel::Channel::Route` renders.
pub(crate) fn Fn(
	Directives:&mut Build,
) -> Result<(), Box<dyn std::error::Error>> {
	Directives.Watch_Existing("../Common/Configuration/Source/Workbench/IPC/Channel.rs");

	Directives.Watch_Existing("../Wind/Source/IPC/ChannelRouteMap.ts");

	let LandRoot = ::Runtime::Root::Fn::Fn().map_err(
		|Each| -> Box<dyn std::error::Error> { Each.to_string().into() },
	)?;

	let Artefact = ::DeriveChannel::Channel::Route::Fn::Fn(&LandRoot)
		.map_err(|Each| -> Box<dyn std::error::Error> { Each.into() })?;

	if ::Generator::Codegen::Engine::Emit::Write::Fn(
		&Artefact.Path,
		&Artefact.Text,
		"Maintain Codegen Sync",
		true,
		None,
	)
	.map_err(|Each| -> Box<dyn std::error::Error> { Each.to_string().into() })?
	.Changed
	{
		return Err(format!(
			"{}: drifted from Common's Route table; run `Maintain Codegen Sync`",
			Artefact.Path.display()
		)
		.into());
	}

	Ok(())
}

use std::path::{Path, PathBuf};

use Compositional::Build::Build::BuildBuild as Build;

use self::Fn as VerifyChannelMirror;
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
