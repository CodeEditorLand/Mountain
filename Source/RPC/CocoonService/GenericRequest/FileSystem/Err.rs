//! # FileSystem::Err: a failed generic response
//!
//! ## What this is
//!
//! Builds a `GenericResponse` carrying an `RpcError` with the caller's code and
//! message.
//!
//! ## What it refuses
//!
//! - A silent failure: the error is always populated, so a handler that failed
//!   cannot return an empty success.

use tonic::Response;

use ::Vine::Generated::{GenericResponse, RpcError};

pub(crate) fn Fn(
	RequestID:u64,

	Code:i32,

	Message:String,
) -> Response<GenericResponse> {
	Response::new(GenericResponse {
		request_identifier:RequestID,
		result:Vec::new(),
		error:Some(RpcError { code:Code, message:Message, data:Vec::new() }),
	})
}
