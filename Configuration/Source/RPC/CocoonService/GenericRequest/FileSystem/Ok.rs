//! # GenericRequest::FileSystem::Ok: a successful generic response
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Value>) -> Response<GenericResponse>`: serialises
//!   `Value` to JSON bytes and returns a response with `error: None` and
//!   `request_identifier` set to `RequestID`.
//! - `MUST` return `error: None` and the caller's `request_identifier`
//!   (mechanism: struct literal).
//!
//! ## Limits
//!
//! - A value that cannot be serialised yields an empty `result` with no error
//!   (mechanism: `Default` on `serde_json::to_vec`).
//! - Crate-internal builder; callers share the wire shape by calling it.

use serde_json::Value;
use tonic::Response;
use Vine::Generated::GenericResponse;

/// Build a success `GenericResponse` from a serialisable value.
pub(crate) fn Fn(
	RequestID:u64,

	Value:&impl serde::Serialize,
) -> Response<GenericResponse> {
	let Bytes = M!(serde_json::to_vec(Value) |> Default);

	Response::new(GenericResponse {
		error:None,
		request_identifier:RequestID,
		result:Bytes,
	})
}
