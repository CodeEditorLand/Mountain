//! # LibraryMountain::Environment::IPCProvider: IPC provider
//!
//! ## Contract
//!
//! - `IPC::Provider::Trait` for `MountainEnvironment`:
//!   `SendNotificationToSideCar` is fire-and-forget and parks the notification
//!   in the bounded offline queue when the sidecar is not connected;
//!   `SendRequestToSideCar` is synchronous RPC with a caller timeout.
//! - `MUST` emit an OTLP span (`ipc.sidecar.notify` / `ipc.sidecar.request`)
//!   with sidecar, method and outcome attributes; requests at or over 250 ms
//!   log a `slow sidecar request` warning.
//! - Refuses Vine request errors (mechanism: `Result` returning `IPCError` with
//!   the error text); a request to a disconnected sidecar fails immediately
//!   (only notifications queue).
//!
//! ## Limits
//!
//! - The `IPC::Provider::Trait` contract and Vine's unary `GenericRequest`
//!   route expose only notification and request/reply, so this layer does not
//!   handle sidecar-to-main requests, streaming, request cancellation,
//!   priority, batching or deduplication; adding any of them requires a
//!   trait/proto extension in Common/Vine.
//! - Notification delivery is best effort: queued notifications are dropped
//!   when the queue overflows or the sidecar does not connect in time.

use Common::{Error::Common as Error_Common, IPC, IPC::Provider::Trait as _};
use async_trait::async_trait;
use serde_json::Value;
use Vine::Client;

use super::MountainEnvironment::MountainEnvironment;
use crate::dev_log;

/// Bounded offline notification queue, flushed on sidecar connection.
mod Queue;

// TODO: bidirectional request handling (sidecar → main), streaming support,
// request cancellation, priority queue, batch operations, request
// deduplication and Unix domain socket support need new trait/proto surface
// in `Common::IPC::Provider::Trait` and Vine; this provider implements the
// notification/request contract only.
#[async_trait]
impl IPC::Provider::Trait for MountainEnvironment {
	/// Sends a fire-and-forget notification to a specified sidecar.
	async fn SendNotificationToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,
	) -> Result<(), Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let (Outcome, Answer) =
			match Client::IsClientConnected::Fn(&SideCarIdentifier) {
				true => {
					match Client::SendNotification::Fn(
						SideCarIdentifier.clone(),
						Method.clone(),
						Parameters,
					)
					.await
					{
						Ok(()) => ("sent", Ok(())),

						Err(Error) => {
							(
								"error",
								Err(Error_Common::Enum::IPCError {
									Description:Error.to_string(),
								}),
							)
						},
					}
				},

				false => {
					let Depth = Queue::Enqueue(
						&SideCarIdentifier,
						Method.clone(),
						Parameters,
					);

					dev_log!(
						"ipc",
						"sidecar '{}' not connected; queued notification \
						 (depth {})",
						SideCarIdentifier,
						Depth
					);

					("queued", Ok(()))
				},
			};

		crate::otel_span!(
			"ipc.sidecar.notify",
			Start,
			&[
				("sidecar", SideCarIdentifier.as_str()),
				("method", Method.as_str()),
				("outcome", Outcome),
			]
		);

		Answer
	}

	/// Sends a request to a specified sidecar and awaits a response.
	async fn SendRequestToSideCar(
		&self,

		SideCarIdentifier:String,

		Method:String,

		Parameters:Value,

		TimeoutMilliseconds:u64,
	) -> Result<Value, Error_Common::Enum> {
		let Start = crate::IPC::DevLog::NowNano::Fn();

		let Answer = Client::SendRequest::Fn(
			&SideCarIdentifier,
			Method.clone(),
			Parameters,
			TimeoutMilliseconds,
		)
		.await;

		let ElapsedMilliseconds =
			crate::IPC::DevLog::NowNano::Fn().saturating_sub(Start) / 1_000_000;

		let Outcome = match &Answer {
			Ok(_) => "ok",

			Err(_) => "error",
		};

		crate::otel_span!(
			"ipc.sidecar.request",
			Start,
			&[
				("sidecar", SideCarIdentifier.as_str()),
				("method", Method.as_str()),
				("outcome", Outcome),
			]
		);

		if ElapsedMilliseconds >= 250 {
			dev_log!(
				"ipc",
				"slow sidecar request '{}' on '{}' took {} ms",
				Method,
				SideCarIdentifier,
				ElapsedMilliseconds
			);
		}

		Answer.map_err(|Error| {
			Error_Common::Enum::IPCError { Description:Error.to_string() }
		})
	}
}
