//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugConfigurationProvider: GetDebugConfigurationProvider

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Gets a debug configuration provider registration by debug type.
	pub fn GetDebugConfigurationProvider(
		&self,

		debug_type:&str,
	) -> Option<DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviders
			.read(debug_type, |_, Provider| Provider.clone())
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Gets a debug configuration provider registration by debug type.
	pub fn GetDebugConfigurationProvider(
		&self,

		debug_type:&str,
	) -> Option<DebugConfigurationProviderRegistration> {
		self.Registry.Read(|Snapshot| {
			Snapshot.DebugConfigurationProviders.get(debug_type).cloned()
		})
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
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugConfigurationProviderRegistration::Struct as DebugConfigurationProviderRegistration,
		DebugState::Struct,
	},
	dev_log,
};
