//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::ImplDefault: ImplDefault

impl Default for Struct {

	fn default() -> Self {
		Self {
			DecorationTypes:Registry::new(),

			DiffInformation:Registry::new(),

			Groups:Registry::new(),

			Insets:Registry::new(),

			NextGroupID:IDCounter::new(1),

			NextInsetID:IDCounter::new(1),

			NextTabID:IDCounter::new(1),

			Tabs:Registry::new(),

			TextEditors:Registry::new(),
		}
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::Struct;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Struct as IDCounter;
