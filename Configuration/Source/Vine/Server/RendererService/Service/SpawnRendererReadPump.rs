//! # LibraryMountain::Vine::Server::RendererService::Service::SpawnRendererReadPump: stream read pump
//!
//! ## Contract
//!
//! - `Fn(Service, Connection, Inbound)`: detached read pump for one
//!   `open_stream` connection: `Notification` and `Request` frames go through
//!   the shared dispatch seam, `Cancel` fires the connection token, `Response`
//!   is ignored (Mountain initiates no requests on this stream), and the
//!   connection is closed when the stream ends.
//!
//! ## Limits
//!
//! - Runs on `tauri::async_runtime::spawn`; frames are dispatched sequentially.

/// Detached read pump for one `open_stream` connection: `Notification` and
/// `Request` frames go through the shared dispatch seam, `Cancel` fires the
/// connection token, `Response` is ignored (Mountain initiates no requests on
/// this stream), and the connection is closed when the stream ends.
pub(in super::super) fn Fn(
	Service:RendererService,

	Connection:Arc<RendererConnection::Struct>,

	mut Inbound:tonic::Streaming<Envelope>,
) {
	let ChannelID = Connection.ChannelID;

	tauri::async_runtime::spawn(async move {
		while let Some(FrameResult) = Inbound.next().await {
			let Frame = match FrameResult {
				Ok(Frame) => Frame,

				Err(Status) => {
					dev_log!(
						"grpc",
						"[RendererService] channel_id={} inbound error: {}",
						ChannelID,
						Status
					);

					break;
				},
			};

			let Some(Payload) = Frame.payload else {
				continue;
			};

			match Payload {
				EnvelopePayload::Notification(Notification) => {
					Service.Dispatch_Notification(Notification).await;
				},

				EnvelopePayload::Request(RequestData) => {
					let Response_ = Service
						.Dispatch_Request(&Connection, RequestData)
						.await;

					let Response_Frame = Envelope {
						channel_id:ChannelID,

						payload:Some(EnvelopePayload::Response(Response_)),
					};

					let Some(Outbound) = &Connection.Outbound else {
						break;
					};

					if Outbound.send(Response_Frame).await.is_err() {
						break;
					}
				},

				EnvelopePayload::Response(_) => {
					dev_log!(
						"grpc",
						"[RendererService] channel_id={} unexpected Response \
						 frame; ignored",
						ChannelID
					);
				},

				EnvelopePayload::Cancel(Cancel) => {
					let RequestID = Cancel.request_identifier_to_cancel;

					match Connection.ActiveOperations.get_cloned(&RequestID) {
						Some(Token) => {
							Token.cancel();

							Connection.ActiveOperations.remove(&RequestID);

							dev_log!(
								"grpc",
								"[RendererService] channel_id={} cancelled \
								 operation {}",
								ChannelID,
								RequestID
							);
						},

						None => {
							dev_log!(
								"grpc",
								"warn: [RendererService] channel_id={} cannot \
								 cancel operation {}: not found",
								ChannelID,
								RequestID
							);
						},
					}
				},
			}
		}

		Service.Close_Connection(ChannelID);
	});

	use futures_util::StreamExt;
}

use std::sync::Arc;

use Vine::Generated::{
	Envelope,
	envelope::Payload as EnvelopePayload,
};

use super::RendererService::Struct as RendererService;

use super::super::Contract::RendererConnection;

use crate::dev_log;
