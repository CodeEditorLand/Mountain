//! # LibraryMountain::Vine::Server::GrpcWeb::Service::GrpcWebBody::ImplHttpBody: body trait
//!
//! ## Contract
//!
//! - `HttpBody` impl: passes data frames through, converts tonic trailers into
//!   one gRPC-Web trailer frame via `EncodeTrailerFrame::Fn`, and emits the
//!   trailers-only status via `EncodeStatusTrailer::Fn` when the body ends
//!   without trailers.
//!
//! ## Limits
//!
//! - Buffers only the trailer frame; data frames stream as they arrive.

use std::{
	pin::Pin,
	task::{Context, Poll},
};

use bytes::Bytes;
use http_body::{Body as HttpBody, Frame};

use super::Struct;

use super::super::super::Framing::{
	EncodeStatusTrailer,
	EncodeTrailerFrame,
};

impl HttpBody for Struct {
	type Data = Bytes;

	type Error = tonic::Status;

	fn is_end_stream(&self) -> bool { self.Done }

	fn poll_frame(
		self: Pin<&mut Self>,

		Context:&mut Context<'_>,
	) -> Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
		let This = self.get_mut();

		if This.Done {
			return Poll::Ready(None);
		}

		if let Some(Trailer) = This.Trailer.take() {
			This.Done = true;

			return Poll::Ready(Some(Ok(Frame::data(Trailer))));
		}

		loop {
			match Pin::new(&mut This.Inner).poll_frame(Context) {
				Poll::Pending => return Poll::Pending,

				Poll::Ready(Some(Ok(Frame))) => {
					if Frame.is_trailers() {
						let Trailers =
							Frame.into_trailers().unwrap_or_default();

						let Initial = This.Initial.take();

						This.Trailer =
							Some(EncodeTrailerFrame::Fn(&Trailers, Initial));

						continue;
					}

					if let Ok(Data) = Frame.into_data() {
						return Poll::Ready(Some(Ok(Frame::data(Data))));
					}

					continue;
				},

				Poll::Ready(Some(Err(Status))) => {
					return Poll::Ready(Some(Err(Status)));
				},

				Poll::Ready(None) => {
					This.Done = true;

					if let Some((Status, Message)) = This.Initial.take() {
						return Poll::Ready(Some(Ok(Frame::data(
							EncodeStatusTrailer::Fn(Status, &Message),
						))));
					}

					return Poll::Ready(None);
				},
			}
		}
	}
}
