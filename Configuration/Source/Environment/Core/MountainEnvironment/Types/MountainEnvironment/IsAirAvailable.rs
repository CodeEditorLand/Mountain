//! # LibraryMountain::Environment::Core::MountainEnvironment::Types::MountainEnvironment::IsAirAvailable: leaf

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
	Command::{Executor, Executor::Trait as _},
	Comments,
	Configuration,
	Configuration::{Inspector::Trait as _, Provider::Trait as _},
	CustomEditor,
	Debug,
	Decoration,
	Diagnostic,
	Diagnostic::Manager::Trait as _,
	Document,
	Document::Provider::Trait as _,
	Environment::{self, Requires},
	Error::Common as Error_Common,
	ExtensionManagement,
	ExtensionManagement::Trait as _,
	FileSystem::{self, Reader, Watcher, Writer},
	IPC,
	IPC::Provider::Trait as _,
	Keybinding,
	Keybinding::Trait as _,
	LanguageFeature::Registry,
	LanguageModel,
	Localization,
	Notebook,
	Output,
	Output::Manager::Trait as _,
	Progress,
	Search,
	Search::Trait as _,
	Secret,
	Secret::Provider::Trait as _,
	SourceControlManagement,
	StatusBar,
	StatusBar::Provider::Trait as _,
	Storage,
	Storage::Provider::Trait as _,
	Synchronization,
	Tasks,
	Terminal,
	Terminal::Provider::Trait as _,
	Testing,
	TreeView,
	TreeView::Provider::Trait as _,
	URIHandler,
	UserInterface::{Provider, Provider::Trait as _},
	Webview,
	Webview::Provider::Trait as _,
	Window,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};

use async_trait::async_trait;

use serde_json::Value;

use tauri::{AppHandle, Manager, Wry};

use crate::{
	ApplicationState::{
		DTO::Extension::ExtensionDescriptionStateDTO::Struct as ExtensionDescriptionStateDTO,
		State::{
			ApplicationState::Struct as ApplicationState,
			FeatureState::ExtensionMetadata,
		},
	},
	dev_log,
};

// Import the macro for generating trait implementations
// Note: Macros annotated with #[macro_export] are available at crate root
use crate::impl_provider;

use super::Struct as MountainEnvironment;
