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
