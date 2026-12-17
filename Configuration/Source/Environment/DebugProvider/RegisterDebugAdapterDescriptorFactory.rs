//! # Mountain::Environment::DebugProvider::RegisterDebugAdapterDescriptorFactory
//!
//! ## What this is
//!
//! Registers a debug adapter descriptor factory for a debug type, recording its
//! handle and owning sidecar in `ApplicationState`.
//!
//! ## What it refuses
//!
//! - Empty `DebugType`: `InvalidArgument`; duplicate/store failures:
//!   `Common::Enum::Unknown`.

use CommonLibrary::Error::Common;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	DebugType:String,

	FactoryHandle:u32,

	SideCarIdentifier:String,
) -> Result<(), Common::Enum> {
	// Validate debug type is non-empty
	if DebugType.is_empty() {
		return Err(Common::Enum::InvalidArgument {
			ArgumentName:"DebugType".to_string(),
			Reason:"DebugType cannot be empty".to_string(),
		});
	}

	dev_log!(
		"exthost",
		"[DebugProvider] Registering DebugAdapterDescriptorFactory for type \
		 '{}' (handle: {}, sidecar: {})",
		DebugType,
		FactoryHandle,
		SideCarIdentifier
	);

	// Store debug adapter descriptor factory registration in ApplicationState
	Environment
		.ApplicationState
		.Feature
		.Debug
		.RegisterDebugAdapterDescriptorFactory(
			DebugType,
			FactoryHandle,
			SideCarIdentifier,
		)
		.map_err(|e| Common::Enum::Unknown { Description:e })?;

	Ok(())
}
