//! # LibraryMountain::Vine::Server::GrpcWeb: server-side gRPC-Web and CORS adapter
//!
//! ## Contract
//!
//! - `GrpcWebLayer` is the `tower::Layer` installed on the Vine `tonic` router.
//!   It accepts binary gRPC-Web (`application/grpc-web` /
//!   `application/grpc-web+proto`) over HTTP/1.1, rewrites the request to the
//!   inner gRPC router, and converts the response back to a gRPC-Web response:
//!   `content-type: application/grpc-web+proto` and a trailing flag-`0x80`
//!   `grpc-status` / `grpc-message` frame. `application/grpc-web-text` is
//!   refused with `415` (Wind's `ConnectWeb` transport sends binary frames).
//! - `OPTIONS` preflight requests answer `204` with `Access-Control-Allow-*`
//!   headers; every adapted response carries `Access-Control-Allow-Origin`,
//!   `Access-Control-Expose-Headers: grpc-status, grpc-message,
//!   grpc-status-details-bin` and `Vary: Origin`.
//! - The adapter only rewrites HTTP framing: authentication
//!   (`SessionInterceptor`), dispatch (`RendererService` /
//!   `dispatch_renderer_method`) and message limits stay in the mounted `tonic`
//!   services.
//! - `MUST` not buffer a streaming response: message frames pass through as
//!   they arrive and the trailer frame is appended when the inner body ends.
//!
//! ## Limits
//!
//! - Binary gRPC-Web only; base64 (`application/grpc-web-text`) is not
//!   implemented.
//! - The adapter relies on `tonic`'s HTTP/1.1 support (`Server::accept_http1`);
//!   `ConnectWeb`'s bidirectional `OpenStream` fallback still uses unary `Call`
//!   plus `Watch`.
//! - CORS allows the caller's `Origin` (or `*` when absent) and does not use
//!   cookies; the per-session `x-vine-auth-token` header is the credential.
//!
//! Because: `ConnectWeb` runs in a browser/Tauri WebView where `fetch` cannot
//! use HTTP/2 trailers, so the renderer needs gRPC-Web framing and CORS on the
//! same loopback Vine port as the native HTTP/2 services.

use std::{
	convert::Infallible,
	future::Future,
	pin::Pin,
	task::{Context, Poll},
};

use bytes::Bytes;
use http::{
	HeaderMap,
	Method,
	Request,
	Response,
	StatusCode,
	header::{self, HeaderValue},
};
use http_body::{Body as HttpBody, Frame};
use tonic::body::Body as TonicBody;
use tower::{Layer, Service};

/// gRPC-Web trailer frame flag (`0x80`).
const TrailerFlag:u8 = 0x80;

/// Tower layer that adapts gRPC-Web/HTTP1 requests to the tonic router and
/// adds CORS headers.
#[derive(Clone, Copy, Debug, Default)]
pub struct GrpcWebLayer;

impl<S> Layer<S> for GrpcWebLayer {
	type Service = GrpcWeb<S>;

	fn layer(&self, Inner:S) -> Self::Service { GrpcWeb { Inner } }
}

/// Service produced by `GrpcWebLayer`.
#[derive(Clone)]
pub struct GrpcWeb<S> {
	Inner:S,
}

impl<S, B> Service<Request<B>> for GrpcWeb<S>
where
	S: Service<Request<B>, Response = Response<TonicBody>, Error = Infallible>
		+ Clone
		+ Send
		+ 'static,
	S::Future: Send + 'static,
	B: HttpBody<Data = Bytes> + Send + 'static,
	B::Error: Into<Box<dyn std::error::Error + Send + Sync>> + Send + 'static,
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

				Apply_Cors(Out.headers_mut(), Origin.as_ref());

				return Ok(Out);
			}

			if Is_Web && Is_Text {
				let mut Out = Response::new(TonicBody::empty());

				*Out.status_mut() = StatusCode::UNSUPPORTED_MEDIA_TYPE;

				Apply_Cors(Out.headers_mut(), Origin.as_ref());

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

				let Initial = Initial_Status(&Parts.headers);

				Parts.headers.insert(
					header::CONTENT_TYPE,
					HeaderValue::from_static("application/grpc-web+proto"),
				);

				Parts.headers.remove(header::CONTENT_LENGTH);

				Apply_Cors(&mut Parts.headers, Origin.as_ref());

				let Wrapped = GrpcWebBody::New(Body, Initial);

				return Ok(Response::from_parts(
					Parts,
					TonicBody::new(Wrapped),
				));
			}

			let Inner_Response = Inner.call(Request).await?;

			if Origin.is_some() {
				let (mut Parts, Body) = Inner_Response.into_parts();

				Apply_Cors(&mut Parts.headers, Origin.as_ref());

				return Ok(Response::from_parts(Parts, Body));
			}

			Ok(Inner_Response)
		})
	}
}

/// Add CORS headers for one response. `Origin` is echoed when present; a
/// missing origin gets `*`.
fn Apply_Cors(Headers:&mut HeaderMap, Origin:Option<&HeaderValue>) {
	Headers.insert(
		header::ACCESS_CONTROL_ALLOW_ORIGIN,
		Origin.cloned().unwrap_or_else(|| HeaderValue::from_static("*")),
	);

	Headers.insert(
		header::ACCESS_CONTROL_ALLOW_METHODS,
		HeaderValue::from_static("POST, OPTIONS"),
	);

	Headers.insert(
		header::ACCESS_CONTROL_ALLOW_HEADERS,
		HeaderValue::from_static(
			"content-type, x-grpc-web, x-user-agent, x-vine-auth-token, te, \
			 grpc-timeout, grpc-encoding, grpc-accept-encoding",
		),
	);

	Headers.insert(
		header::ACCESS_CONTROL_EXPOSE_HEADERS,
		HeaderValue::from_static(
			"grpc-status, grpc-message, grpc-status-details-bin",
		),
	);

	Headers.insert(
		header::ACCESS_CONTROL_MAX_AGE,
		HeaderValue::from_static("600"),
	);

	Headers.insert(header::VARY, HeaderValue::from_static("Origin"));
}

/// Read a trailers-only status from the inner response headers.
fn Initial_Status(Headers:&HeaderMap) -> Option<(u16, String)> {
	let Status = Headers
		.get("grpc-status")
		.and_then(|Value| Value.to_str().ok())
		.and_then(|Value| Value.trim().parse::<u16>().ok())?;

	let Message = Headers
		.get("grpc-message")
		.and_then(|Value| Value.to_str().ok())
		.unwrap_or("")
		.to_string();

	Some((Status, Sanitize(Message)))
}

/// Strip CR/LF so a message cannot break the trailer header line.
fn Sanitize(Message:String) -> String { Message.replace(['\r', '\n'], " ") }

/// Wrap a tonic body so its trailers become a gRPC-Web trailer frame.
struct GrpcWebBody {
	Inner:TonicBody,

	Initial:Option<(u16, String)>,

	Trailer:Option<Bytes>,

	Done:bool,
}

impl GrpcWebBody {
	fn New(Inner:TonicBody, Initial:Option<(u16, String)>) -> Self {
		Self { Done:false, Initial, Inner, Trailer:None }
	}
}

impl HttpBody for GrpcWebBody {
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
							Some(Encode_Trailer_Frame(&Trailers, Initial));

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
							Encode_Status_Trailer(Status, &Message),
						))));
					}

					return Poll::Ready(None);
				},
			}
		}
	}
}

/// Encode one gRPC-Web trailer frame from tonic trailers (or the initial
/// trailers-only status when the body ends without trailers).
fn Encode_Trailer_Frame(
	Headers:&HeaderMap,

	Fallback:Option<(u16, String)>,
) -> Bytes {
	let Status = Headers
		.get("grpc-status")
		.and_then(|Value| Value.to_str().ok())
		.and_then(|Value| Value.trim().parse::<u16>().ok())
		.or_else(|| Fallback.as_ref().map(|(Status, _)| *Status))
		.unwrap_or(0);

	let Message = Headers
		.get("grpc-message")
		.and_then(|Value| Value.to_str().ok())
		.map(str::to_string)
		.or_else(|| Fallback.map(|(_, Message)| Message))
		.unwrap_or_default();

	Encode_Status_Trailer(Status, &Sanitize(Message))
}

/// Encode a flag-`0x80` trailer frame carrying `grpc-status` and
/// `grpc-message`.
fn Encode_Status_Trailer(Status:u16, Message:&str) -> Bytes {
	let mut Body = format!("grpc-status: {Status}\r\n");

	if !Message.is_empty() {
		Body.push_str(&format!("grpc-message: {Message}\r\n"));
	}

	let Body = Body.as_bytes();

	let mut Out = Vec::with_capacity(5 + Body.len());

	Out.push(TrailerFlag);

	Out.extend_from_slice(&(Body.len() as u32).to_be_bytes());

	Out.extend_from_slice(Body);

	Bytes::from(Out)
}

#[cfg(test)]
mod Tests {
	use super::*;

	#[test]
	fn Trailer_Frame_Has_Flag_Length_And_Status() {
		let Frame = Encode_Status_Trailer(0, "ok");

		assert_eq!(Frame[0], 0x80);

		let Length =
			u32::from_be_bytes([Frame[1], Frame[2], Frame[3], Frame[4]])
				as usize;

		assert_eq!(Length, Frame.len() - 5);

		let Text = std::str::from_utf8(&Frame[5..]).expect("utf8");

		assert!(Text.contains("grpc-status: 0\r\n"));

		assert!(Text.contains("grpc-message: ok\r\n"));
	}

	#[test]
	fn Sanitize_Removes_Line_Breaks() {
		assert_eq!(Sanitize("a\r\nb".to_string()), "a  b");
	}
}
