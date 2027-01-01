//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetResolvedConfiguration: GetResolvedConfiguration

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Returns the cached resolved configuration for `DebugType`.
	pub fn GetResolvedConfiguration(
		&self,

		DebugType:&str,
	) -> Option<serde_json::Value> {
		self.ResolvedConfigurations.read(DebugType, |_, Entry| Entry.clone())
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Returns the cached resolved configuration for `DebugType`.
	pub fn GetResolvedConfiguration(
		&self,

		DebugType:&str,
	) -> Option<serde_json::Value> {
		self.Registry.Read(|Snapshot| {
			Snapshot.ResolvedConfigurations.get(DebugType).cloned()
		})
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow,
	dev_log,
};
