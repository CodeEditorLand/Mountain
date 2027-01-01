//! # LibraryMountain::RPC::Cocoon::CocoonService::ImplCocoonService: `CocoonService` for `Struct`

#[async_trait]
impl CocoonService for CocoonCocoonService {

	/// Outbound stream of `Envelope` frames for `open_channel_from_mountain`.
	type OpenChannelFromMountainStream = std::pin::Pin<
		Box<
			dyn tonic::codegen::tokio_stream::Stream<
					Item = Result<Vine::Generated::Envelope, tonic::Status>,

				> + Send
				+ 'static,

		>,

	>;

	/// Opens the bidirectional channel and returns the outbound `Envelope`
	/// stream.
	async fn open_channel_from_mountain(
		&self,

		request:tonic::Request<tonic::Streaming<Vine::Generated::Envelope>>,
	) -> Result<
		tonic::Response<Self::OpenChannelFromMountainStream>,

		tonic::Status,

	> {
		let ChannelID = NextChannelID::Const.fetch_add(1, Ordering::Relaxed);

		let (OutTx, OutRx) = mpsc::channel::<Vine::Generated::Envelope>(1024);

		// A new open supersedes every existing channel for the Cocoon peer
		// (there is exactly one Cocoon sidecar): a restarted Cocoon leaves
		// stale registry entries whose senders route in-flight responses
		// into a dead stream. Drop the stored senders so registry pushes
		// only reach the new channel; each stale pump removes its own
		// (already-gone) entry when its inbound stream ends.
		let mut StaleChannelIDs:Vec<u64> = Vec::new();

		let _ = CHANNEL_REGISTRY::Const.scan::<u64, ()>(.., |Key, _| {
			StaleChannelIDs.push(*Key);

			std::ops::ControlFlow::Continue(())
		});

		for StaleChannelID in StaleChannelIDs {
			if CHANNEL_REGISTRY::Const.remove(&StaleChannelID).is_some() {
				dev_log!(
					"cocoon",

					"[CocoonService] open_channel_from_mountain channel_id={} \
					 drains stale channel_id={}",
					ChannelID,

					StaleChannelID
				);
			}
		}

		// A new Cocoon channel means a fresh (or restarted) extension host:
		// drop the orphan-contract state registered by the previous host so
		// URI openers, progress reports, shell integrations and
		// file-decoration providers cannot route to dead handles.
		crate::Environment::MountainEnvironment::OrphanProvider::Reconnect::Clear_On_Reconnect::Fn(
			&self.Environment,
		)
		.await;

		// Register the outbound sender so other subsystems can push frames
		// to this stream using the channel_id.
		// swallow-policy: justified: channel registry insert returns the
		// replaced sender; not a failure
		let _ = CHANNEL_REGISTRY::Const.insert(ChannelID, OutTx.clone());

		dev_log!(
			"cocoon",

			"[CocoonService] open_channel_from_mountain channel_id={}",

			ChannelID
		);

		// Detached read pump so this method returns the outbound stream
		// immediately and Cocoon can begin receiving frames.
		SpawnChannelReadPump::Fn(
			self.clone(),

			ChannelID,

			request.into_inner(),

			OutTx,
		);

		use futures_util::StreamExt;

		Ok(tonic::Response::new(Box::pin(
			ReceiverStream::new(OutRx).map(|E| Ok(E)),
		)))
	}

	/// Process Mountain requests from Cocoon (generic request-response).
	/// Implementation in `GenericRequest::Dispatcher`.
	async fn process_mountain_request(
		&self,

		request:Request<GenericRequestMsg>,
	) -> Result<Response<GenericResponse>, Status> {
		return GenericRequest::Dispatcher::Fn(self, request).await;
	}

	/// Send Mountain notifications to Cocoon (generic fire-and-forget).
	/// Implementation in `GenericNotification::Dispatcher`.
	async fn send_mountain_notification(
		&self,

		request:Request<GenericNotificationMsg>,
	) -> Result<Response<Empty>, Status> {
		return GenericNotification::Dispatcher::Fn(self, request).await;
	}

	/// Cancels the operation identified by the request.
	async fn cancel_operation(
		&self,

		request:Request<CancelOperationRequest>,
	) -> Result<Response<Empty>, Status> {
		Initialization::CancelOperation::Fn(self, request.into_inner()).await
	}
}

use std::sync::atomic::Ordering;

use async_trait::async_trait;

use tokio::sync::mpsc;

use tokio_stream::wrappers::ReceiverStream;

use tonic::{Request, Response, Status};

use Vine::Generated::{
	CancelOperationRequest,
	Empty,
	GenericNotification as GenericNotificationMsg,
	GenericRequest as GenericRequestMsg,
	GenericResponse,
	cocoon_service_server::CocoonService,
};

use crate::dev_log;

use super::super::{
	CHANNEL_REGISTRY,
	GenericNotification,
	GenericRequest,
	Initialization,
	NextChannelID,
	SpawnChannelReadPump,
	CocoonCocoonService,
};
