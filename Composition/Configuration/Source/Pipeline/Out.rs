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

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;

use crate::{
	Config::{Cfg::Fn as EmitCfgFlags, Environment::Fn as PrewarmEnvironment},
	Fact::{
		Agent::EmitAgentDirectories::Fn as EmitAgentDirectories,
		Constants::EmitConstants::Fn as EmitConstants,
		EffectClaims::EmitEffectClaims::Fn as EmitEffectClaims,
		Lifecycle::EmitLifecycle::Fn as EmitLifecycle,
		TauriConfig::EmitTauriConfig::Fn as EmitTauriConfig,
	},
	Model::{
		Emit::{
			EmitEditorModel::Fn as EmitEditorModel,
			EmitTrackModel::Fn as EmitTrackModel,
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
		Prepare_Frontend::Fn as Prepare_Frontend,
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
		SourceGeneratedRoot::Const as SourceGeneratedRoot,
	},
	Registry::{
		SettleExpandedRegistries::Fn as SettleExpandedRegistries,
		SettleRegistries::Fn as SettleRegistries,
	},
	Tauri,
	Tauri::{
		Configure_Tauri::Fn as Configure_Tauri,
		Ensure_Extensions_Manifest::Fn as Ensure_Extensions_Manifest,
	},
};
