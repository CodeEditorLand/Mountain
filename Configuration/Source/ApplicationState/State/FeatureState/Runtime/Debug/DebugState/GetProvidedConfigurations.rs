//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetProvidedConfigurations: GetProvidedConfigurations

impl Struct {
	/// Returns the cached configurations provided for `DebugType`.
	pub fn GetProvidedConfigurations(
		&self,

		DebugType:&str,
	) -> Option<Vec<serde_json::Value>> {
		self.ProvidedConfigurations
			.read(DebugType, |_, Entry| Entry.as_array().cloned())
			.flatten()
	}
}

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;
use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct,
	dev_log,
};
