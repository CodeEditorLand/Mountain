//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugConfigurationProviders: GetDebugConfigurationProviders

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Gets every configuration provider registered for `debug_type`, in
	/// registration order.
	pub fn GetDebugConfigurationProviders(
		&self,

		debug_type:&str,
	) -> Vec<DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviderLists
			.read(debug_type, |_, Providers| Providers.clone())
			.unwrap_or_default()
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Gets every configuration provider registered for `debug_type`, in
	/// registration order.
	pub fn GetDebugConfigurationProviders(
		&self,

		debug_type:&str,
	) -> Vec<DebugConfigurationProviderRegistration> {
		self.Registry.Read(|Snapshot| {
			Snapshot
				.DebugConfigurationProviderLists
				.get(debug_type)
				.cloned()
				.unwrap_or_default()
		})
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugConfigurationProviderRegistration::DebugDebugConfigurationProviderRegistration as DebugConfigurationProviderRegistration,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};
