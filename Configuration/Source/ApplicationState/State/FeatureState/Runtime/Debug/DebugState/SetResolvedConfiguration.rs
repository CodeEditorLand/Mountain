//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetResolvedConfiguration: SetResolvedConfiguration

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;

impl Struct {
	/// Caches the last resolved configuration for `DebugType`.
	pub fn SetResolvedConfiguration(
		&self,

		DebugType:&str,

		Configuration:serde_json::Value,
	) {
		let _ = self
			.ResolvedConfigurations
			.insert(DebugType.to_string(), Configuration);
	}
}
