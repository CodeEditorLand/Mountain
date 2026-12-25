//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		Self {
			CellStatusBarEvents:Registry::new(),

			CellStatusBarProviders:Registry::new(),

			Controllers:Registry::new(),

			Documents:Registry::new(),

			Editors:Registry::new(),

			Executions:Registry::new(),

			KernelDetectionTasks:Registry::new(),

			KernelMessages:Registry::new(),

			KernelSourceActionProviders:Registry::new(),

			KernelSourceActions:Registry::new(),

			Kernels:Registry::new(),

			NextDocumentID:IdCounter::new(1),

			NextEditorID:IdCounter::new(1),

			NextMessagingID:IdCounter::new(1),

			NotebookExecutions:Registry::new(),

			Renderers:Registry::new(),

			RendererMessages:Registry::new(),

			Serializers:Registry::new(),

			Variables:Registry::new(),
		}
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::NotebookState::Struct;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IdCounter::Struct as IdCounter;
