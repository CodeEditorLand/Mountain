//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetProvidedConfigurations: SetProvidedConfigurations

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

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
impl Struct {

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
