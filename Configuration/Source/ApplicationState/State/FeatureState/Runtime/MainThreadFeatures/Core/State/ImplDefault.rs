//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::State::ImplDefault: ImplDefault

impl Default for Struct {

	fn default() -> Self {
		Self {
			Chat:Default::default(),

			Editors:Default::default(),

			LanguageModels:Default::default(),

			Notebooks:Default::default(),

			Services:Default::default(),

			Testing:Default::default(),
		}
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::State::Struct;
