//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::AnnounceDefaultProfile: leaf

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
use super::super::Default::SendDefaultProfile::Fn as SendDefaultProfile;
use super::super::Default::MarkDefaultProfilePhase::Fn as MarkDefaultProfilePhase;
use super::LastNotifiedShellSlot::Fn as LastNotifiedShellSlot;
/// Advances the state machine and sends `$acceptDefaultProfile`.
///
/// When `OnlyWhenChanged` is true the notification is skipped (and
/// `ChangedNotified` is not recorded) when the resolved default shell path
/// matches the last one Cocoon accepted.
pub(in crate::Environment::Runtime::TerminalProvider) async fn Fn(
	Environment:&MountainEnvironment,

	DefaultProfile:&super::super::super::super::super::Terminal::Types::ResolvedProfile::Struct,

	AutomationProfile:&super::super::super::super::super::Terminal::Types::ResolvedProfile::Struct,

	OnlyWhenChanged:bool,
) -> bool {
	MarkDefaultProfilePhase("ShellResolved");

	MarkDefaultProfilePhase("ProfileSelected");

	if OnlyWhenChanged {
		let Same = LastNotifiedShellSlot().lock().as_deref()
			== Some(DefaultProfile.Path.as_str());

		if Same {
			return false;
		}
	}

	let Provider:Arc<dyn IPC::Provider::Trait> = Environment.Require();

	let Sent =
		SendDefaultProfile(&Provider, DefaultProfile, AutomationProfile).await;

	if Sent {
		*LastNotifiedShellSlot().lock() = Some(DefaultProfile.Path.clone());

		MarkDefaultProfilePhase("ChangedNotified");
	}

	Sent
}
