//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::ImplDefault: ImplDefault

impl Default for FeaturesChatState {

	fn default() -> Self {
		Self {
			ActiveChatSession:Registry::new(),

			Agents:Registry::new(),

			AgentCompletionsProviders:Registry::new(),

			CustomAgents:Registry::new(),

			ContextItems:Registry::new(),

			ContextProviders:Registry::new(),

			CoreDebugSubscriptions:Registry::new(),

			Customizations:Registry::new(),

			DebugEvents:Registry::new(),

			DebugLogProviders:Registry::new(),

			Hooks:Registry::new(),

			Instructions:Registry::new(),

			Notifications:Registry::new(),

			OutputRenderers:Registry::new(),

			ParticipantDetectionProviders:Registry::new(),

			PromptFileProviders:Registry::new(),

			PromptFiles:Registry::new(),

			Plugins:Registry::new(),

			Quotas:Registry::new(),

			SessionContentProviders:Registry::new(),

			SessionCustomizationProviders:Registry::new(),

			SessionInputStates:Registry::new(),

			SessionItemControllers:Registry::new(),

			SessionItems:Registry::new(),

			Sessions:Registry::new(),

			Skills:Registry::new(),

			SlashCommands:Registry::new(),

			StatusEntries:Registry::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}


use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::FeaturesChatState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;
