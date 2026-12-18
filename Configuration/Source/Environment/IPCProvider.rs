//! # Mountain::Environment::IPCProvider
//!
//! ## What this is
//!
//! `IPC::Provider::Trait` for `MountainEnvironment`:
//! `SendNotificationToSideCar` (fire-and-forget; when the sidecar is not
//! connected the notification is parked in the bounded offline queue and
//! flushed on connection) and `SendRequestToSideCar` (synchronous RPC with
//! caller timeout), delegating transport to the Vine gRPC client over
//! JSON-RPC 2.0.
//!
//! ## What it refuses
//!
//! - Vine errors: `Common::Enum::IPCError` with the error text; a request to a
//!   disconnected sidecar fails immediately (only notifications queue).

use Common::{Error::Common, IPC, IPC::Provider::Trait as _};
use async_trait::async_trait;
use serde_json::Value;
use ::Vine::Client;

use super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

/// Bounded offline notification queue, flushed on sidecar connection.
mod Queue;

// TODO: bidirectional request handling (sidecar → main), streaming support,
// request cancellation, priority queue, batch operations, request
// deduplication, Unix domain socket support, latency/success-rate telemetry.
#[async_trait]
impl IPC::Provider::Trait for MountainEnvironment {
	/// Sends a fire-and-forget notification to a specified sidecar.
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,
	) -> Result<(), Common::Enum> {
		match Client::IsClientConnected::Fn(&SideCarIdentifier) {
			true => {
				Client::SendNotification::Fn(
					SideCarIdentifier,
					Method,
					Parameters,
				)
				.await
				.map_err(|Error| {
					Common::Enum::IPCError { Description:Error.to_string() }
				})
			},

			false => {
				let Depth =
					Queue::Enqueue(&SideCarIdentifier, Method, Parameters);

				dev_log!(
					"ipc",
					"sidecar '{}' not connected; queued notification (depth \
					 {})",
					SideCarIdentifier,
					Depth
				);

				Ok(())
			},
		}
	}

	/// Sends a request to a specified sidecar and awaits a response.
	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,
	) -> Result<Value, Common::Enum> {
		Client::SendRequest::Fn(
			&SideCarIdentifier,
			Method,
			Parameters,
			TimeoutMilliseconds,
		)
		.await
		.map_err(|Error| {
			Common::Enum::IPCError { Description:Error.to_string() }
		})
	}
}
