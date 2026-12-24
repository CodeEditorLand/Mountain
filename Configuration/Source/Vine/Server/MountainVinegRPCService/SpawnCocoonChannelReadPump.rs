//! # LibraryMountain::Vine::Server::MountainVinegRPCService::SpawnCocoonChannelReadPump: Cocoon stream pump
//!
//! ## Contract
//!
//! - `Fn(Service, ChannelID, Inbound, OutTx)`: detached read pump for the
//!   Cocoon→Mountain bidirectional `Envelope` stream
//!   (`open_channel_from_cocoon`): Notification → `send_cocoon_notification`;
//!   Request → `process_cocoon_request` with the response pushed back via
//!   `OutTx`; Response → unexpected on this direction, logged and dropped;
//!   Cancel → `cancel_operation`. Removes the `CHANNEL_REGISTRY` entry when the
//!   stream closes so stale senders are not retained.
//!
//! ## Limits
//!
//! - Runs on `tauri::async_runtime::spawn`; frames are handled sequentially.

/// Detached read pump for the Cocoon→Mountain bidirectional `Envelope`
/// stream (`open_channel_from_cocoon`). Mirrors
/// `RPC::CocoonService::SpawnChannelReadPump` for the `MountainService`
/// context: Notification → `send_cocoon_notification`; Request →
/// `process_cocoon_request` with the response pushed back via the outbound
/// sender; Response → unexpected on this direction, logged and dropped;
/// Cancel → `cancel_operation` (fires the matching `ActiveOperations`
/// token). Removes the `CHANNEL_REGISTRY` entry when the stream closes so
/// stale senders are not retained.
pub async fn Fn(
	Service:MountainVinegRPCService,

	ChannelID:u64,

	mut Inbound:tonic::Streaming<Vine::Generated::Envelope>,

	OutTx:tokio::sync::mpsc::Sender<Vine::Generated::Envelope>,
) {
	tauri::async_runtime::spawn(async move {
		while let Some(FrameResult) = Inbound.next().await {
			let Frame = M!(Take_Ok(FrameResult, F, Status, {
				dev_log!(
					"grpc",
					"[MountainVinegRPCService] channel_id={} inbound error: {}",
					ChannelID,
					Status
				);

				break;
			}));

			match M!(Take_Some_Or(Frame.payload, P, continue)) {
				Payload::Notification(N) => {
					let _ =
						Service.send_cocoon_notification(Request::new(N)).await;
				},
				Payload::Request(R) => {
					let RequestIdentifier = R.request_identifier;

					if OutTx
						.send(
							match Service
								.process_cocoon_request(Request::new(R))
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
												error:Some(RPCError {
													code:Status.code() as i32,
													data:Vec::new(),
													message:Status
														.message()
														.to_string(),
												}),
												request_identifier:
													RequestIdentifier,
												result:Vec::new(),
											},
										)),
									}
								},
							},
						)
						.await
						.is_err()
					{
						break;
					}
				},
				Payload::Response(_) => {
					dev_log!(
						"grpc",
						"[MountainVinegRPCService] channel_id={} unexpected \
						 Response frame; ignored",
						ChannelID
					);
				},
				Payload::Cancel(C) => {
					let _ = Service.cancel_operation(Request::new(C)).await;
				},
			}
		}

		crate::RPC::Cocoon::CocoonService::CHANNEL_REGISTRY::Const
			.remove(&ChannelID);

		dev_log!(
			"grpc",
			"[MountainVinegRPCService] open_channel_from_cocoon channel_id={} \
			 closed",
			ChannelID
		);
	});

	use futures_util::StreamExt;
	use Vine::Generated::{Envelope, envelope::Payload};
}

use tonic::Request;
use Vine::Generated::{
	GenericResponse,
	RpcError as RPCError,
	mountain_service_server::MountainService as _,
};

use super::MountainVinegRPCService::Struct as MountainVinegRPCService;

use crate::dev_log;
