//! # LibraryMountain::RPC::Cocoon::CocoonService::SpawnChannelReadPump: detached channel read pump
//!
//! ## Contract
//!
//! - `Fn(<Service>, <ChannelID>, <Inbound>, <OutTx>) -> ()`: spawns a task that
//!   reads `Envelope` frames from `Inbound`; notifications go to
//!   `GenericNotification::Dispatcher::Fn`, requests go to
//!   `GenericRequest::Dispatcher::Fn` and their responses are pushed through
//!   `OutTx`; dispatcher errors become `RPCError` responses.
//! - `MUST` remove the `CHANNEL_REGISTRY` entry when the pump exits (mechanism:
//!   unconditional `CHANNEL_REGISTRY.remove` after the loop).
//! - Refuses unexpected `Response` frames by logging and dropping them; treats
//!   `Cancel` as a deliberate no-op (mechanism: `match`).
//! - Ends the pump on a stream error or a closed `OutTx` receiver.
//! - Under `ReactorSessions` the pump delegates to `ChannelSession::Run`:
//!   notifications and requests run as independent tasks bounded by a
//!   per-stream semaphore, while `Cancel` remains a deliberate no-op.
//!
//! ## Limits
//!
//! - Does not await the spawned task or propagate its errors to the caller.
//! - Does not support cancellation of an in-flight request (`Cancel` is ignored
//!   in both modes).
//! - Error responses carry the status code and message with empty `data`.

/// Spawns the read pump that dispatches inbound envelopes for one channel.
pub(crate) fn Fn(
	Service:super::super::Struct,

	ChannelID:u64,

	mut Inbound:tonic::Streaming<Vine::Generated::Envelope>,

	OutTx:mpsc::Sender<Vine::Generated::Envelope>,
) {
	#[cfg(feature = "ReactorSessions")]
	{
		tauri::async_runtime::spawn(super::ChannelSession::Run(
			Service, ChannelID, Inbound, OutTx,
		));

		return;
	}

	#[cfg(not(feature = "ReactorSessions"))]
	{
		tauri::async_runtime::spawn(async move {
			while let Some(FrameResult) = Inbound.next().await {
				let Frame = M!(Take_Ok(FrameResult, F, Status, {
					dev_log!(
						"cocoon",
						"[CocoonService] channel_id={} inbound error: {}",
						ChannelID,
						Status
					);

					break;
				}));

				match M!(Take_Some_Or(Frame.payload, P, continue)) {
					Payload::Notification(N) => {
						// Reuse the unary notification dispatcher verbatim.
						let _ = super::GenericNotification::Dispatcher::Fn(
							&Service,
							tonic::Request::new(N),
						)
						.await;
					},
					Payload::Request(R) => {
						let RequestID = R.request_identifier;

						// Reuse the unary request dispatcher; wrap the result
						// into a Response envelope and push it back.

						match OutTx
							.send(match super::GenericRequest::Dispatcher::Fn(
								&Service,
								tonic::Request::new(R),
							)
							.await
							{
								Ok(gRPCResponse) => {
									Envelope {
										channel_id:ChannelID,
										payload:Some(Payload::Response(
											gRPCResponse.into_inner(),
										)),
									}
								},
								Err(Status) => {
									Envelope {
										channel_id:ChannelID,
										payload:Some(Payload::Response(
											GenericResponse {
												error:Some(RpcError {
													code:Status.code() as i32,
													data:Vec::new(),
													message:Status
														.message()
														.to_string(),
												}),
												request_identifier:RequestID,
												result:Vec::new(),
											},
										)),
									}
								},
							})
							.await
						{
							Ok(()) => {},
							Err(_) => break, /* Receiver closed - peer
							                  * disconnected. */
						}
					},
					Payload::Response(_) => {
						// Responses on the Mountain-inbound direction are
						// unexpected; drop silently.
						dev_log!(
							"cocoon",
							"[CocoonService] channel_id={} unexpected Response \
							 frame; ignored",
							ChannelID
						);
					},
					Payload::Cancel(_) => {
						// Best-effort cancel; the unary path has no cancel
						// support so this is a deliberate no-op.
					},
				}
			}

			// Pump exited - remove the registry entry so stale senders are
			// not retained.
			super::super::CHANNEL_REGISTRY::Const.remove(&ChannelID);

			dev_log!(
				"cocoon",
				"[CocoonService] open_channel_from_mountain channel_id={} \
				 closed",
				ChannelID
			);
		});
	}

	use Vine::Generated::{
		Envelope,
		GenericResponse,
		RpcError,
		envelope::Payload,
	};
	use futures_util::StreamExt;
}

use tokio::sync::mpsc;

use crate::dev_log;
