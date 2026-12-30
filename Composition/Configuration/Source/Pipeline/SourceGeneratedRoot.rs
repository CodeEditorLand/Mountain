//! # MountainComposition::Pipeline::SourceGeneratedRoot: The Rest-derived directory the generated tables are written to.

/// The Rest-derived directory the generated tables are written to.
pub(crate) const Const:&str =
	Common::Surface::Path::Roots::RestGeneratedRoot::Const;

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
	Fn,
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
		Require_Fact::Fn as Require_Fact,
		Run::Fn as Run,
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
