//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetResolvedConfiguration: SetResolvedConfiguration

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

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

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Caches the last resolved configuration for `DebugType`.
	pub async fn SetResolvedConfiguration(
		&self,

		DebugType:&str,

		Configuration:serde_json::Value,
	) {
		self.Registry.SetResolvedConfiguration(DebugType, Configuration).await;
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
