//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetResolvedConfiguration: GetResolvedConfiguration

impl Struct {
	/// Returns the cached resolved configuration for `DebugType`.
	pub fn GetResolvedConfiguration(
		&self,

		DebugType:&str,
	) -> Option<serde_json::Value> {
		self.ResolvedConfigurations.read(DebugType, |_, Entry| Entry.clone())
	}
}

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;
