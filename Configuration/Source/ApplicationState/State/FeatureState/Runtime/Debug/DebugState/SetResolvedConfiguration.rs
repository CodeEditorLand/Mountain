//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetResolvedConfiguration: SetResolvedConfiguration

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
