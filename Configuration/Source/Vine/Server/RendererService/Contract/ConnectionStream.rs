//! # LibraryMountain::Vine::Server::RendererService::Contract::ConnectionStream: outbound stream
//!
//! ## Contract
//!
//! - `Struct { Inner, Service, ChannelID }`: outbound stream for one
//!   connection; removes the connection when the client drops the stream.
//!
//! ## Limits
//!
//! - Holds the owning service clone so cleanup runs on drop.

pub mod ImplDrop;

pub mod ImplStream;

/// Outbound stream for one connection; removes the connection when the client
/// drops the stream.
pub(in super::super) struct ContractConnectionStream {
	/// Frames pushed by the service.
	pub(in super::super) Inner:
		tokio_stream::wrappers::ReceiverStream<Envelope>,

	/// Owning service for connection cleanup.
	pub(in super::super) Service: RendererService,

	/// Channel id of the connection to remove on drop.
	pub(in super::super) ChannelID: u64,
}

use Vine::Generated::Envelope;

use super::super::Service::RendererService::ServiceRendererService as RendererService;
