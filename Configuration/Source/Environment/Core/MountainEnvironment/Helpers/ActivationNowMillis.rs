//! # LibraryMountain::Environment::Core::MountainEnvironment::Helpers::ActivationNowMillis: leaf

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
	UriHandler,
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

use super::super::Types::MountainEnvironment::Struct as MountainEnvironment;
/// Wall-clock milliseconds used by extension activation state transitions.
pub(in crate::Environment::Core::MountainEnvironment) fn Fn() -> u64 {
	std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|Duration| Duration.as_millis() as u64)
		.unwrap_or(0)
}
