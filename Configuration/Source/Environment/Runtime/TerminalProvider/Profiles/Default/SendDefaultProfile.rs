//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Default::SendDefaultProfile: leaf

use std::{
	io::Write,
	sync::{Arc, OnceLock},
};
use bbtree::BBTreeMap;
use Common::{
	Environment::Requires::Trait as _,
	Error::Common as Error_Common,
	IPC,
	IPC::{Provider::Trait as _, SkyEvent},
	LanguageFeature::DTO::ProviderType,
	Terminal,
	Terminal::Provider::Trait as _,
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
use super::super::super::super::super::{MountainEnvironment::MountainEnvironment, Utility};
use crate::{
	ApplicationState::DTO::Extension::ProviderRegistrationDTO::Struct as ProviderRegistrationDTO,
	ApplicationState::DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};

use super::super::super::Output::Fn::Fn as Fn;
/// Sends the default and automation terminal profiles.
///
/// Returns whether the notification was accepted by Cocoon. The ext host fires
/// `env.onDidChangeShell` only when the default profile path changed.
pub(in crate::Environment::Runtime::TerminalProvider) async fn Fn(
	Provider:&Arc<dyn IPC::Provider::Trait>,

	DefaultProfile:&super::super::super::super::super::Terminal::Types::ResolvedProfile::Struct,

	AutomationProfile:&super::super::super::super::super::Terminal::Types::ResolvedProfile::Struct,
) -> bool {
	let Payload = json!([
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
	]);

	match Provider
		.SendNotificationToSideCar(
			"cocoon-main".to_string(),
			"$acceptDefaultProfile".to_string(),
			Payload,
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
