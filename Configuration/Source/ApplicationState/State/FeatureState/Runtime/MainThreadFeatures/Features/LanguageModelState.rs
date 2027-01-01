//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState: LanguageModelState

/// Language-model and tool registries.
pub struct FeaturesLanguageModelState {
	/// Vendor -> provider registration.
	pub Providers: Registry,

	/// Tool id -> tool registration.
	pub Tools: Registry,

	/// Embedding-provider handle -> registration.
	pub EmbeddingProviders: Registry,

	/// AI embedding-vector provider handle -> registration.
	pub AIEmbeddingVectorProviders: Registry,

	/// Related-information-provider handle -> registration.
	pub RelatedInformationProviders: Registry,

	/// Settings-search-provider handle -> registration.
	pub SettingsSearchProviders: Registry,

	/// File-ignore-provider handle -> registration.
	pub FileIgnoreProviders: Registry,

	/// Chat request id -> `{ from, modelId, messages, options, status }`.
	pub ChatRequests: Registry,

	/// Chat request id -> array of streamed response parts.
	pub Responses: Registry,

	/// Tool call id -> `{ toolId, parameters, progress, result }`.
	pub ToolInvocations: Registry,

	/// Vendor/model selection -> selected model descriptors.
	pub SelectedModels: Registry,

	/// Embedding model -> computed embeddings.
	pub Embeddings: Registry,

	/// Related-information type -> computed information.
	pub RelatedInformation: Registry,

	/// Settings-search handle -> array of search results.
	pub SettingsSearchResults: Registry,

	/// Language-model proxy provider handle -> `{ handle, sidecar }`.
	pub ProxyProviders: Registry,

	/// MCP server-definition provider id -> `{ providerId, handle, sidecar }`.
	pub MCPServerDefinitionProviders: Registry,
}

pub mod ImplDefault;

/// Language-model-state reactor tests (only compiled under
/// `ReactorMainThread`).
#[cfg(feature = "ReactorMainThread")]
pub mod Reactor;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;
