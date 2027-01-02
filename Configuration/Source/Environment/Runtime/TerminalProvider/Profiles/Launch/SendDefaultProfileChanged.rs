//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::SendDefaultProfileChanged: re-resolves the default profile after a `terminal.integrated.*` configuration change and announces it when the shell changed

/// Re-resolves the default profile after a `terminal.integrated.*`
/// configuration change and announces it when the shell changed.
///
/// The ext host's `$acceptDefaultProfile` fires `env.onDidChangeShell` for a
/// changed default profile path. Returns whether a notification was sent.
pub(crate) async fn Fn(Environment: &MountainEnvironment) -> bool {
	let (DefaultProfile, AutomationProfile) =
		super::super::super::super::super::MountainEnvironment::EnvironmentProvider::Identity::ResolveTerminalProfiles::Fn(
			Environment,
		)
		.await;

	AnnounceDefaultProfile(
		Environment,
		&DefaultProfile,
		&AutomationProfile,
		true,
	)
	.await
}

use std::{
	io::Write,
	sync::{Arc, OnceLock},
};

use Common::{
	Environment::Requires::EnvironmentRequires as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::IPCProviderTrait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
	Services::Surface::Terminal::Provider::TerminalProviderTrait as _,
};
use async_trait::async_trait;
use parking_lot::Mutex;
use portable_pty::{
	CommandBuilder,
	MasterPty,
	NativePtySystem,
	PtySize,
	PtySystem,
};
use serde_json::{Value, json};
use tauri::Emitter;
use tokio::sync::mpsc as TokioMPSC;

use super::{
	super::super::super::super::{
		MountainEnvironment::MountainEnvironment,
		Utility,
	},
	AnnounceDefaultProfile::Fn as AnnounceDefaultProfile,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
