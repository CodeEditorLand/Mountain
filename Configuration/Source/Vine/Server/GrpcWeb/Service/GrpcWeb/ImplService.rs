//! # LibraryMountain::Vine::Server::GrpcWeb::Service::GrpcWeb::ImplService: service trait
//!
//! ## Contract
//!
//! - `Service<Request<B>>`: `OPTIONS` answers `204` with CORS; binary gRPC-Web
//!   is rewritten to gRPC and the response wrapped with `GrpcWebBody::Struct`;
//!   `application/grpc-web-text` is refused with `415`; non-Web requests pass
//!   through with CORS headers when an `Origin` is present.
//!
//! ## Limits
//!
//! - Rewrites HTTP framing only; authentication, dispatch and message limits
//!   stay in the mounted tonic services.

use std::{
	convert::Infallible,
	future::Future,
	pin::Pin,
	task::{Context, Poll},
};

use bytes::Bytes;
use http::{
	Method,
	Request,
	Response,
	StatusCode,
	header::{self, HeaderValue},
};
use http_body::Body as HttpBody;
use tonic::body::Body as TonicBody;
use tower::Service;

use super::Struct;

use super::super::GrpcWebBody;

use super::super::super::Headers::{
	ApplyCors,
	InitialStatus,
};

impl<S, B, ResBody> Service<Request<B>> for Struct<S>
where
	S: Service<Request<B>, Response = Response<ResBody>, Error = Infallible>
		+ Clone
		+ Send
		+ 'static,
	S::Future: Send + 'static,
	B: HttpBody<Data = Bytes> + Send + 'static,
	B::Error: Into<Box<dyn std::error::Error + Send + Sync>> + Send + 'static,
	ResBody: HttpBody<Data = Bytes> + Send + 'static,
	ResBody::Error: Into<Box<dyn std::error::Error + Send + Sync>> + Send + 'static,
{
	type Response = Response<TonicBody>;

	type Error = Infallible;

	type Future = Pin<
		Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send>,
	>;

	fn poll_ready(
		&mut self,

		Context:&mut Context<'_>,
	) -> Poll<Result<(), Self::Error>> {
		self.Inner.poll_ready(Context)
	}

	fn call(&mut self, Request:Request<B>) -> Self::Future {
		let Is_Preflight = Request.method() == Method::OPTIONS;

		let Content_Type = Request
			.headers()
			.get(header::CONTENT_TYPE)
			.and_then(|Value| Value.to_str().ok())
			.unwrap_or("");

		let Is_Web = Content_Type.starts_with("application/grpc-web");

		let Is_Text = Content_Type.starts_with("application/grpc-web-text");

		let Origin = Request.headers().get(header::ORIGIN).cloned();

		let mut Inner = self.Inner.clone();

		Box::pin(async move {
			if Is_Preflight {
				let mut Out = Response::new(TonicBody::empty());

				*Out.status_mut() = StatusCode::NO_CONTENT;

				ApplyCors::Fn(Out.headers_mut(), Origin.as_ref());

				return Ok(Out);
			}

			if Is_Web && Is_Text {
				let mut Out = Response::new(TonicBody::empty());

				*Out.status_mut() = StatusCode::UNSUPPORTED_MEDIA_TYPE;

				ApplyCors::Fn(Out.headers_mut(), Origin.as_ref());

				return Ok(Out);
			}

			if Is_Web {
				let (mut Parts, Body) = Request.into_parts();

				Parts.headers.insert(
					header::CONTENT_TYPE,
					HeaderValue::from_static("application/grpc"),
				);

				Parts.headers.remove("x-grpc-web");

				Parts.headers.remove("x-user-agent");

				Parts
					.headers
					.insert(header::TE, HeaderValue::from_static("trailers"));

				let Web_Request = Request::from_parts(Parts, Body);

				let Inner_Response = Inner.call(Web_Request).await?;

				let (mut Parts, Body) = Inner_Response.into_parts();

				let Initial = InitialStatus::Fn(&Parts.headers);

				Parts.headers.insert(
					header::CONTENT_TYPE,
					HeaderValue::from_static("application/grpc-web+proto"),
				);

				Parts.headers.remove(header::CONTENT_LENGTH);

				ApplyCors::Fn(&mut Parts.headers, Origin.as_ref());

				let Wrapped =
					GrpcWebBody::Struct::New(TonicBody::new(Body), Initial);

				return Ok(Response::from_parts(
					Parts,
					TonicBody::new(Wrapped),
				));
			}

			let Inner_Response = Inner.call(Request).await?;

			let (mut Parts, Body) = Inner_Response.into_parts();

			if Origin.is_some() {
				ApplyCors::Fn(&mut Parts.headers, Origin.as_ref());
			}

			Ok(Response::from_parts(Parts, TonicBody::new(Body)))
		})
	}
}

impl<S> tonic::server::NamedService for Struct<S>
where
	S: tonic::server::NamedService,
{
	const NAME: &'static str = S::NAME;
}
