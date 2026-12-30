//! # MountainComposition::Pipeline::Require_Fact: Refuse a missing required fact instead of reusing a stale generated file.

/// Refuse a missing required fact instead of reusing a stale generated file.
///
/// # Errors
///
/// Returns a message naming the absent fact and the generated file it would
/// derive when `At` is not a file.
pub(crate) fn Fn(At:&Path, What:&str, File:&str) -> Result<(), String> {
	match At.is_file() {
		true => Ok(()),

		false => {
			Err(format!(
				"{What} facts absent ({}); cannot derive {File}",
				At.display()
			))
		},
	}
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
		Out::Fn as Out,
		Prepare_Frontend::Fn as Prepare_Frontend,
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
