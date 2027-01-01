//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetProvidedConfigurations: SetProvidedConfigurations

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Caches the configurations provided for `DebugType`.
	pub fn SetProvidedConfigurations(
		&self,

		DebugType:&str,

		Configurations:Vec<serde_json::Value>,
	) {
		let _ = self.ProvidedConfigurations.insert(
			DebugType.to_string(),

			serde_json::Value::Array(Configurations),
		);
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Caches the configurations provided for `DebugType`.
	pub async fn SetProvidedConfigurations(
		&self,

		DebugType:&str,

		Configurations:Vec<serde_json::Value>,
	) {
		self.Registry
			.SetProvidedConfigurations(DebugType, Configurations)
			.await;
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
