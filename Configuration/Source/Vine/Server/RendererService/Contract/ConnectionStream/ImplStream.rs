//! # LibraryMountain::Vine::Server::RendererService::Contract::ConnectionStream::ImplStream: stream trait
//!
//! ## Contract
//!
//! - `Stream::poll_next`: forwards the inner `ReceiverStream` frames, mapping
//!   each to `Ok`.
//!
//! ## Limits
//!
//! - Adds no buffering or filtering of its own.

impl Stream for ContractConnectionStream {

	type Item = Result<Envelope, Status>;

	fn poll_next(
		mut self: Pin<&mut Self>,

		Context_:&mut Context<'_>,
	) -> Poll<Option<Self::Item>> {
		Pin::new(&mut self.Inner).poll_next(Context_).map(|Item| Item.map(Ok))
	}
}

use std::{
	pin::Pin,
	task::{Context, Poll},
};

use futures_util::Stream;

use tonic::Status;

use Vine::Generated::Envelope;

use super::ContractConnectionStream;
