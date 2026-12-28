//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::State: State

/// Aggregate MainThread feature state stored in `FeatureState::State`.
pub struct Struct {

	/// Testing registries.
	pub Testing:TestingState,

	/// Notebook registries.
	pub Notebooks:NotebookState,

	/// Chat registries.
	pub Chat:ChatState,

	/// Language-model and tool registries.
	pub LanguageModels:LanguageModelState,

	/// Editor registries.
	pub Editors:EditorState,

	/// Power, tunnel, MCP, speech, timeline and service registries.
	pub Services:ServiceState,
}

pub mod ImplDefault;

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::Struct as TestingState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::Struct as NotebookState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ChatState::Struct as ChatState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct as LanguageModelState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::Struct as EditorState;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState;
