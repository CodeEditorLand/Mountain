//! # LibraryMountain::Environment::Runtime::DebugProvider::RegisterDebugAdapterDescriptorFactory: register
//!
//! ## Contract
//!
//! - `Fn(<Environment>, <DebugType>, <FactoryHandle>, <SideCarIdentifier>) ->
//!   Result<(), Error_Common::Enum>`: records the debug adapter descriptor
//!   factory handle and owning sidecar for `DebugType` in `ApplicationState`.
//! - Refuses empty `DebugType` (mechanism: `Result` returning
//!   `InvalidArgument`) and store failures (mechanism: `map_err` returning
//!   `Unknown`).
//!
//! ## Limits
//!
//! - Does not validate that the sidecar exists or is connected.

/// Records a debug adapter descriptor factory for `DebugType`.
///
/// # Errors
///
/// Returns `InvalidArgument` when `DebugType` is empty, or `Unknown` when
/// storing the registration fails.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	DebugType: String,

	FactoryHandle: u32,

	SideCarIdentifier: String,
) -> Result<(), Error_Common::ErrorCommon> {
	// Validate debug type is non-empty
	if DebugType.is_empty() {
		return Err(Error_Common::ErrorCommon::InvalidArgument {
			ArgumentName: "DebugType".to_string(),
			Reason: "DebugType cannot be empty".to_string(),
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
	#[cfg(not(feature = "ReactorDebug"))]
	let Registration = Environment
		.ApplicationState
		.Feature
		.Debug
		.RegisterDebugAdapterDescriptorFactory(
			DebugType,
			FactoryHandle,
			SideCarIdentifier,
		);

	#[cfg(feature = "ReactorDebug")]
	let Registration = Environment
		.ApplicationState
		.Feature
		.Debug
		.RegisterDebugAdapterDescriptorFactory(
			DebugType,
			FactoryHandle,
			SideCarIdentifier,
		)
		.await;

	Registration
		.map_err(|e| Error_Common::ErrorCommon::Unknown { Description: e })?;

	Ok(())
}

use Common::Error::Common as Error_Common;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
