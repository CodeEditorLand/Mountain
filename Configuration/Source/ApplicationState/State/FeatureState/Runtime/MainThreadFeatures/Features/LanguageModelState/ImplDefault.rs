//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::ImplDefault: ImplDefault

impl Default for FeaturesLanguageModelState {
	fn default() -> Self {
		Self {
			AIEmbeddingVectorProviders: Registry::new(),

			ChatRequests: Registry::new(),

			EmbeddingProviders: Registry::new(),

			Embeddings: Registry::new(),

			FileIgnoreProviders: Registry::new(),

			MCPServerDefinitionProviders: Registry::new(),

			Providers: Registry::new(),

			ProxyProviders: Registry::new(),

			RelatedInformation: Registry::new(),

			RelatedInformationProviders: Registry::new(),

			Responses: Registry::new(),

			SelectedModels: Registry::new(),

			SettingsSearchProviders: Registry::new(),

			SettingsSearchResults: Registry::new(),

			ToolInvocations: Registry::new(),

			Tools: Registry::new(),
		}
	}
}

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::FeaturesLanguageModelState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;
