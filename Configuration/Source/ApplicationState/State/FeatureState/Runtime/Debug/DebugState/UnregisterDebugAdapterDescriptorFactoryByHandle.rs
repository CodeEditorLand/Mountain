//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::UnregisterDebugAdapterDescriptorFactoryByHandle: UnregisterDebugAdapterDescriptorFactoryByHandle

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Removes the adapter descriptor factory whose handle matches.
	pub fn UnregisterDebugAdapterDescriptorFactoryByHandle(
		&self,

		handle:u32,
	) -> Option<DebugAdapterDescriptorFactoryRegistration> {
		let mut Keys = Vec::new();

		let _ = self.DebugAdapterDescriptorFactories.scan::<String, ()>(
			..,

			|DebugType, Factory| {
				if Factory.Body.FactoryHandle == handle {
					Keys.push(DebugType.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		let mut Removed = None;

		for Key in Keys {
			Removed = self.DebugAdapterDescriptorFactories.remove(&Key);
		}

		let _ = self.Registrations.Release_Debug(&format!("factory:{handle}"));

		Removed
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Removes the adapter descriptor factory whose handle matches.
	pub async fn UnregisterDebugAdapterDescriptorFactoryByHandle(
		&self,

		handle:u32,
	) -> Option<DebugAdapterDescriptorFactoryRegistration> {
		let _ = self.Registrations.Release_Debug(&format!("factory:{handle}"));

		self.Registry.UnregisterAdapterDescriptorFactoryByHandle(handle).await
	}
}

use std::sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugAdapterDescriptorFactoryRegistration::DebugDebugAdapterDescriptorFactoryRegistration as DebugAdapterDescriptorFactoryRegistration,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};
