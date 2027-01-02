//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Default::SendDefaultProfile: sends the default and automation terminal profiles

/// Sends the default and automation terminal profiles.
///
/// Returns whether the notification was accepted by Cocoon. The ext host fires
/// `env.onDidChangeShell` only when the default profile path changed.
pub(crate) async fn Fn(
	Provider: &Arc<dyn IPC::Provider::IPCProviderTrait>,

	DefaultProfile: &Terminal::Resolve::Resolved,

	AutomationProfile: &Terminal::Resolve::Resolved,
) -> bool {
	match Provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$acceptDefaultProfile".to_string(),
			json!([
				{
					"args": DefaultProfile.Args,
					"name": DefaultProfile.Name,
					"path": DefaultProfile.Path
				},

				{
					"args": AutomationProfile.Args,
					"name": AutomationProfile.Name,
					"path": AutomationProfile.Path
				}
			]),
		)
		.await
	{
		Ok(()) => true,

		Err(Error) => {
			dev_log!(
				"terminal",
				"warn: [TerminalProvider] $acceptDefaultProfile notify failed: {}",
				Error
			);

			false
		},
	}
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
	Terminal,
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

use super::super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
