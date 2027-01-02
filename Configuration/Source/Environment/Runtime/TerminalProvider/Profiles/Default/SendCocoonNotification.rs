//! # LibraryMountain::Environment::Runtime::TerminalProvider::Profiles::Default::SendCocoonNotification: sends one reverse notification to Cocoon through the IPC provider

/// Sends one reverse notification to Cocoon through the IPC provider.
///
/// `ReactorProviders` classification: a fire-and-forget notification (for
/// example `$acceptTerminalOpened`, `$acceptProcessInput`,
/// `$acceptProcessShutdown`, `$acceptTerminalDimensions`,
/// `$acceptProcessResize`, `$closeTerminal`,
/// `$initEnvironmentVariableCollections`), never a request. It goes through
/// `IPC::Provider::Trait::SendNotificationToSideCar`, which is reactor-backed
/// under `ReactorBestEffort` (bounded per-sidecar best-effort submit) and keeps
/// the direct/offline-queue path otherwise; a non-accepted outcome is logged
/// below, never silently discarded.
///
/// Under the native extension-host RPC relay the stock renderer's
/// `MainThreadTerminalService` / `MainThreadTerminalShellIntegration` own these
/// flows and emit the equivalent notifications, so this leaf is a no-op; the
/// non-native fallback (no native relay) keeps sending so Cocoon's reverse
/// terminal mirror records Mountain terminal ids.
pub(crate) async fn Fn(
	Provider: &Arc<dyn IPC::Provider::IPCProviderTrait>,

	Method: &str,

	Payload: Value,
) {
	if crate::IPC::WindServiceHandlers::ExtensionManagement::Cocoon::NativeExtensionHostRPC::IsActive() {
		return;
	}

	M!(Provider
	.SendNotificationToSideCar(
		"cocoon-main".to_string(),

		Method.to_string(),

		Payload,
	)
	.await |> Best_Effort(|Error| dev_log!(
		"terminal",

		"warn: [TerminalProvider] {} notify failed: {}",

		Method,

		Error
	)));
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
