//! # GenericRequest::FileSystem::Result::Err: a failed generic response
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Code>, <Message>) -> Response<GenericResponse>`: builds
//!   a response with `request_identifier` set to `RequestID`, `error` set to
//!   `Some(RPCError { code, data: [], message })`, and an empty `result`.
//! - `MUST` populate `error` (mechanism: `Some` constructed unconditionally).
//!
//! ## Limits
//!
//! - `data` is always empty; no structured error payload is carried.
//! - Crate-internal builder; callers share the wire shape by calling it.

/// Build an error `GenericResponse` with the caller's code and message.
pub(crate) fn Fn(
	RequestID: u64,

	Code: i32,

	Message: String,
) -> Response<GenericResponse> {
	Response::new(GenericResponse {
		error: Some(RPCError {
			code: Code,
			data: Vec::new(),
			message: Message,
		}),
		request_identifier: RequestID,
		result: Vec::new(),
	})
}

use tonic::Response;
use Vine::Generated::{GenericResponse, RPCError};
