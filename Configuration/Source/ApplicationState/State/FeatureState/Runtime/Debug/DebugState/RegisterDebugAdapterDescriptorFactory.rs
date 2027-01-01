//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterDebugAdapterDescriptorFactory: RegisterDebugAdapterDescriptorFactory

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {

	/// Registers a debug adapter descriptor factory.
	pub fn RegisterDebugAdapterDescriptorFactory(
		&self,

		debug_type:String,

		factory_handle:u32,

		sidecar_identifier:String,
	) -> Result<(), String> {
		if let Err(Refusal) = self.Registrations.Replace_Debug(
			&format!("factory:{factory_handle}"),

			&sidecar_identifier,
		) {
			return Err(Refusal.Message);
		}

		let _ = self.DebugAdapterDescriptorFactories.insert(
			debug_type,

			DebugAdapterDescriptorFactoryRegistration::New(
				factory_handle,

				sidecar_identifier,
			),
		);

		Ok(())
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {

	/// Registers a debug adapter descriptor factory.
	pub async fn RegisterDebugAdapterDescriptorFactory(
		&self,

		debug_type:String,

		factory_handle:u32,

		sidecar_identifier:String,
	) -> Result<(), String> {
		if let Err(Refusal) = self.Registrations.Replace_Debug(
			&format!("factory:{factory_handle}"),

			&sidecar_identifier,
		) {
			return Err(Refusal.Message);
		}

		self.Registry
			.RegisterAdapterDescriptorFactory(
				debug_type,

				factory_handle,

				sidecar_identifier,
			)
			.await;

		Ok(())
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
