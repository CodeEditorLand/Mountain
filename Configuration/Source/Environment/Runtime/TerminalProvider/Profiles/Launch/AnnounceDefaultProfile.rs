//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::AnnounceDefaultProfile: advances the state machine and sends `$acceptDefaultProfile`

/// Advances the state machine and sends `$acceptDefaultProfile`.
///
/// When `OnlyWhenChanged` is true the notification is skipped (and
/// `ChangedNotified` is not recorded) when the resolved default shell path
/// matches the last one Cocoon accepted.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	DefaultProfile: &Terminal::Resolve::Resolved,

	AutomationProfile: &Terminal::Resolve::Resolved,

	OnlyWhenChanged: bool,
) -> bool {
	MarkDefaultProfilePhase("ShellResolved");

	MarkDefaultProfilePhase("ProfileSelected");

	if OnlyWhenChanged {
		if LastNotifiedShellSlot().lock().as_deref()
			== Some(DefaultProfile.Path.as_str())
		{
			return false;
		}
	}

	let Provider: Arc<dyn IPC::Provider::IPCProviderTrait> =
		Environment.Require();

	let Sent =
		SendDefaultProfile(&Provider, DefaultProfile, AutomationProfile).await;

	if Sent {
		*LastNotifiedShellSlot().lock() = Some(DefaultProfile.Path.clone());

		MarkDefaultProfilePhase("ChangedNotified");
	}

	Sent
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

use super::{
	super::{
		super::super::super::{
			MountainEnvironment::MountainEnvironment,
			Utility,
		},
		Default::{
			MarkDefaultProfilePhase::Fn as MarkDefaultProfilePhase,
			SendDefaultProfile::Fn as SendDefaultProfile,
		},
	},
	LastNotifiedShellSlot::Fn as LastNotifiedShellSlot,
};
use crate::{
	ApplicationState::DTO::{
		Extension::ProviderRegistrationDTO::ExtensionProviderRegistrationDTO as ProviderRegistrationDTO,
		Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	},
	IPC::SkyEmit::LogSkyEmit,
	dev_log,
};
