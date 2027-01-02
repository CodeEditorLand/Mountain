//! # LibraryMountain::Environment::Core::MountainEnvironment::Types::MountainEnvironment::CreateWithAir: creates a new `MountainEnvironment` with an optional Air gRPC client

impl MountainEnvironment {
	/// Creates a new `MountainEnvironment` with an optional Air gRPC client.
	///
	/// Use this constructor when the Air service is available at startup.
	/// The `AirClient` enables cloud-backed operations such as remote secret
	/// storage and over-the-air updates.
	#[cfg(feature = "AirIntegration")]
	pub fn CreateWithAir(
		ApplicationHandle: AppHandle<Wry>,

		ApplicationState: Arc<ApplicationState>,

		AirClient: Option<AirServiceClient<tonic::transport::Channel>>,
	) -> Self {
		dev_log!(
			"lifecycle",
			"[MountainEnvironment] New instance created with Air client: {}",
			AirClient.is_some()
		);

		Self { AirClient, ApplicationHandle, ApplicationState }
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
