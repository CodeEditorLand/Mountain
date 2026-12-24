//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Launch::SendDefaultProfileAtInit: leaf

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
use super::AnnounceDefaultProfile::Fn as AnnounceDefaultProfile;
/// Announces the resolved default and automation profiles at Cocoon init.
///
/// Called once the gRPC connection is established so the ext host has a real
/// default shell before the first terminal is created. Returns whether the
/// notification was accepted.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,
) -> bool {
	let (DefaultProfile, AutomationProfile) =
		super::super::super::super::super::MountainEnvironment::EnvironmentProvider::Identity::ResolveTerminalProfiles::Fn(
			Environment,
		)
		.await;

	AnnounceDefaultProfile(
		Environment,
		&DefaultProfile,
		&AutomationProfile,
		false,
	)
	.await
}
