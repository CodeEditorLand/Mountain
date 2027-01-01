//! # LibraryMountain::Vine::Server::gRPCWeb: server-side gRPC-Web and CORS adapter
//!
//! ## Contract
//!
//! - `Service::gRPCWebLayer::ServicegRPCWebLayer` is the `tower::Layer`
//!   installed on the Vine `tonic` router. It accepts binary gRPC-Web
//!   (`application/grpc-web` / `application/grpc-web+proto`) over HTTP/1.1,
//!   rewrites the request to the inner gRPC router, and converts the response
//!   back to a gRPC-Web response: `content-type: application/grpc-web+proto`
//!   and a trailing flag-`0x80` `grpc-status` / `grpc-message` frame.
//!   `application/grpc-web-text` is refused with `415` (Wind's `ConnectWeb`
//!   transport sends binary frames).
//! - `OPTIONS` preflight requests answer `204` with `Access-Control-Allow-*`
//!   headers; every adapted response carries `Access-Control-Allow-Origin`,
//!   `Access-Control-Expose-Headers: grpc-status, grpc-message,
//!   grpc-status-details-bin` and `Vary: Origin`.
//! - The adapter only rewrites HTTP framing: authentication
//!   (`SessionInterceptor`), dispatch (`RendererService` /
//!   `Transport::RendererAdapter::Operations::DispatchRendererMethod::Fn`) and
//!   message limits stay in the mounted `tonic` services.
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
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Framing;

pub mod Headers;

pub mod Service;

#[cfg(test)]
mod Tests;
