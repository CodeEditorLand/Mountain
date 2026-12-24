//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetProvidedConfigurations: GetProvidedConfigurations

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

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
