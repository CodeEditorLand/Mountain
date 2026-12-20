//! # Mountain::ProcessManagement::CocoonManagement::SendInitializationHandshake: extension host handshake
//!
//! ## Contract
//!
//! - `Fn(SideCarIdentifier: &str, Environment: &Arc<MountainEnvironment>) ->
//!   Result<(), Error_Common::Enum>`: waits 200 ms, constructs the
//!   `IExtensionHostInitData` payload, sends `InitializeExtensionHost` with
//!   `HandshakeTimeoutMilliseconds` (60 s) and validates that the response is
//!   `"initialized"`.
//! - Refuses payload construction, send, unexpected response or no response
//!   with `IPCError` naming the failure (mechanism: `Result`/`match`).
//!
//! ## Limits
//!
//! - Does not retry a failed handshake.
//! - Does not verify extension-host health after the response.

use std::{sync::Arc, time::Duration};

use Common::Error::Common as Error_Common;
use tokio::time::sleep;

use crate::{
	Environment::MountainEnvironment::MountainEnvironment,
	ProcessManagement::InitializationData,
	dev_log,
};

/// Sends the extension-host initialization payload and validates the
/// handshake response.
///
/// # Errors
///
/// Returns `IPCError` when the payload cannot be constructed, the request
/// fails, or the response is missing or not `"initialized"`.
pub(crate) async fn Fn(
	SideCarIdentifier:&str,

	Environment:&Arc<MountainEnvironment>,
) -> Result<(), Error_Common::Enum> {
	dev_log!(
		"cocoon",
		"[CocoonManagement] Connected to Cocoon. Sending initialization \
		 data..."
	);

	// Brief delay to ensure Cocoon's gRPC service handlers are fully registered
	// after bindAsync resolves (race condition on fast connections like attempt
	// 1)
	sleep(Duration::from_millis(200)).await;

	// Construct initialization payload
	let MainInitializationData =
		InitializationData::ConstructExtensionHostInitializationData(
			Environment,
		)
		.await
		.map_err(|Error| {
			Error_Common::Enum::IPCError {
				Description:format!(
					"Failed to construct initialization data: {}",
					Error
				),
			}
		})?;

	// Send initialization request with timeout
	let Response = crate::Vine::Client::SendRequest::Fn(
		SideCarIdentifier,
		"InitializeExtensionHost".to_string(),
		MainInitializationData,
		super::HandshakeTimeoutMilliseconds,
	)
	.await
	.map_err(|Error| {
		Error_Common::Enum::IPCError {
			Description:format!(
				"Failed to send initialization request to Cocoon: {}",
				Error
			),
		}
	})?;

	// Validate handshake response
	match Response.as_str() {
		Some("initialized") => {
			dev_log!(
				"cocoon",
				"[CocoonManagement] Cocoon handshake complete. Extension host \
				 is ready."
			);
		},

		Some(other) => {
			return Err(Error_Common::Enum::IPCError {
				Description:format!(
					"Cocoon initialization failed with unexpected response: {}",
					other
				),
			});
		},

		None => {
			return Err(Error_Common::Enum::IPCError {
				Description:"Cocoon initialization failed: no response \
				             received"
					.to_string(),
			});
		},
	}

	Ok(())
}
