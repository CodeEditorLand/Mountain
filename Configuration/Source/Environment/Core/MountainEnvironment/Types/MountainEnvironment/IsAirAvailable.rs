//! # LibraryMountain::Environment::Core::MountainEnvironment::Types::MountainEnvironment::IsAirAvailable: checks whether the Air service is reachable and healthy

impl MountainEnvironment {
	/// Checks whether the Air service is reachable and healthy.
	///
	/// Calls the Air gRPC `HealthCheck` RPC on a cloned client (tonic
	/// clients are cheap to clone and their methods take `&mut self`) with a
	/// two-second budget. Returns `false` when no client is attached, the RPC
	/// errors, or it times out.
	#[cfg(feature = "AirIntegration")]
	pub async fn IsAirAvailable(&self) -> bool {
		match &self.AirClient {
			Some(AirClient) => {
				let mut Client = AirClient.clone();

				match tokio::time::timeout(
					std::time::Duration::from_secs(2),
					Client.health_check(HealthCheckRequest {}),
				)
				.await
				{
					Ok(Ok(Response)) => {
						let Healthy = Response.into_inner().healthy;

						dev_log!(
							"lifecycle",
							"[MountainEnvironment] Air health check: \
							 healthy={}",
							Healthy
						);

						Healthy
					},

					Ok(Err(Status)) => {
						dev_log!(
							"lifecycle",
							"warn: [MountainEnvironment] Air health check \
							 failed: {}",
							Status
						);

						false
					},

					Err(_) => {
						dev_log!(
							"lifecycle",
							"warn: [MountainEnvironment] Air health check \
							 timed out"
						);

						false
					},
				}
			},

			None => {
				dev_log!(
					"lifecycle",
					"[MountainEnvironment] No Air client configured"
				);

				false
			},
		}
	}
}

use std::sync::Arc;

// Import Air service client when Air integration is enabled
#[cfg(feature = "AirIntegration")]
use Air::Vine::Generated::air::{
	HealthCheckRequest,
	air_service_client::AirServiceClient,
};
use Common::{
	Authentication,
	Chat,
	Command::{Executor, Executor::CommandExecutor as _},
	Comments,
	Configuration,
	Configuration::{
		Inspector::ConfigurationInspector as _,
		Provider::ConfigurationProvider as _,
	},
	CustomEditor,
	Debug,
	Decoration,
	Diagnostic,
	Diagnostic::Manager::DiagnosticManager as _,
	Document,
	Document::Provider::DocumentProviderTrait as _,
	Environment::{self, Requires},
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::ContractExtensionManagement as _,
	FileSystem::{self, Reader, Watcher, Writer},
	IPC,
	IPC::Provider::IPCProviderTrait as _,
	Keybinding,
	Keybinding::WorkbenchKeybinding as _,
	LanguageFeature::Registry,
	LanguageModel,
	Localization,
	Notebook,
	Output,
	Output::Manager::OutputManagerTrait as _,
	Progress,
	Search,
	Search::WorkbenchSearch as _,
	Secret,
	Secret::Provider::SecretProviderTrait as _,
	Services::Surface::Terminal::Provider::TerminalProviderTrait as _,
	SourceControlManagement,
	StatusBar,
	StatusBar::Provider::StatusBarProviderTrait as _,
	Storage,
	Storage::Provider::StorageProviderTrait as _,
	Synchronization,
	Tasks,
	Testing,
	TreeView,
	TreeView::Provider::TreeViewProviderTrait as _,
	URIHandler,
	UserInterface::{Provider, Provider::UserInterfaceProviderTrait as _},
	Webview,
	Webview::Provider::WebviewProviderTrait as _,
	Window,
	Workspace,
	Workspace::{
		EditApplier::WorkspaceEditApplier as _,
		Provider::WorkspaceProviderTrait as _,
	},
};
use async_trait::async_trait;
use serde_json::Value;
use tauri::{AppHandle, Manager, Wry};

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::ExtensionExtensionDescriptionStateDTO as ExtensionDescriptionStateDTO,
		State::{
			ApplicationState::StateApplicationState as ApplicationState,
			FeatureState::ExtensionMetadata,
		},
	},
	dev_log,
};
// Import the macro for generating trait implementations
// Note: Macros annotated with #[macro_export] are available at crate root
use crate::impl_provider;
use super::TypesMountainEnvironment as MountainEnvironment;
