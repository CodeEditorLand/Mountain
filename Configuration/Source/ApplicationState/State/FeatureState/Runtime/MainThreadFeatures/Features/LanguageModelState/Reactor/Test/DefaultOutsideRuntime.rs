//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `LanguageModelState::default()` must be valid outside a Tokio runtime:
	// every registry handle starts with an empty snapshot (and every counter
	// handle at 1), spawning nothing until an async write.
	let State = LanguageModelState::default();

	assert!(State.Providers.IsEmpty());

	assert!(State.Tools.IsEmpty());

	assert!(State.EmbeddingProviders.IsEmpty());

	assert!(State.AIEmbeddingVectorProviders.IsEmpty());

	assert!(State.RelatedInformationProviders.IsEmpty());

	assert!(State.SettingsSearchProviders.IsEmpty());

	assert!(State.FileIgnoreProviders.IsEmpty());

	assert!(State.ChatRequests.IsEmpty());

	assert!(State.Responses.IsEmpty());

	assert!(State.ToolInvocations.IsEmpty());

	assert!(State.SelectedModels.IsEmpty());

	assert!(State.Embeddings.IsEmpty());

	assert!(State.RelatedInformation.IsEmpty());

	assert!(State.SettingsSearchResults.IsEmpty());

	assert!(State.ProxyProviders.IsEmpty());

	assert!(State.MCPServerDefinitionProviders.IsEmpty());

	let Aggregate = MainThreadState::default();

	assert!(Aggregate.LanguageModels.Providers.IsEmpty());

	assert!(Aggregate.LanguageModels.MCPServerDefinitionProviders.IsEmpty());
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::State::CoreStateRow as MainThreadState,
	Features::LanguageModelState::FeaturesLanguageModelState as LanguageModelState,
};
