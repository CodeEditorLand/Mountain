//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::State: State

/// Aggregate MainThread feature state stored in `FeatureState::State`.
pub struct CoreStateRow {
	/// Testing registries.
	pub Testing: TestingState,

	/// Notebook registries.
	pub Notebooks: NotebookState,

	/// Chat registries.
	pub Chat: ChatState,

	/// Language-model and tool registries.
	pub LanguageModels: LanguageModelState,

	/// Editor registries.
	pub Editors: EditorState,

	/// Power, tunnel, MCP, speech, timeline and service registries.
	pub Services: ServiceState,
}

pub mod ImplDefault;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::TestingTestingState as TestingState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::FeaturesNotebookState as NotebookState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::FeaturesChatState as ChatState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::FeaturesLanguageModelState as LanguageModelState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::FeaturesEditorState as EditorState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState;
