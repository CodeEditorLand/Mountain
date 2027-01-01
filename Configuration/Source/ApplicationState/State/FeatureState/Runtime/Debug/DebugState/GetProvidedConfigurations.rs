//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetProvidedConfigurations: GetProvidedConfigurations

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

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

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Returns the cached configurations provided for `DebugType`.
	pub fn GetProvidedConfigurations(
		&self,

		DebugType:&str,
	) -> Option<Vec<serde_json::Value>> {
		self.Registry.Read(|Snapshot| {
			Snapshot
				.ProvidedConfigurations
				.get(DebugType)
				.and_then(|Entry| Entry.as_array().cloned())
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
