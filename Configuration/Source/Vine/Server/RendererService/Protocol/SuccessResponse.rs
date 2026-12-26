//! # LibraryMountain::Vine::Server::RendererService::Protocol::SuccessResponse: success response builder
//!
//! ## Contract
//!
//! - `Fn(RequestIdentifier, Result) -> GenericResponse`: builds a successful
//!   response; a result that cannot be serialized becomes a `-32603` error
//!   response instead of a panic.
//!
//! ## Limits
//!
//! - Serializes `Result` to JSON bytes; failure logs and maps to
//!   `ErrorResponse::Fn`.

/// Builds a successful response; a result that cannot be serialized becomes a
/// `-32603` error response instead of a panic.
pub(in super::super) fn Fn(
	RequestIdentifier:u64,

	Result:&Value,
) -> GenericResponse {

	match serde_json::to_vec(Result) {
		Ok(Result_Bytes) => {
			GenericResponse {
				error:None,

				request_identifier:RequestIdentifier,

				result:Result_Bytes,
			}
		},

		Err(Error) => {
			dev_log!(
				"grpc",

				"error: [RendererService] Failed to serialize result: {}",

				Error
			);

			ErrorResponse::Fn(
				RequestIdentifier,

				-32603,

				"Failed to serialize response".to_string(),

				None,
			)
		},
	}
}

use serde_json::Value;

use Vine::Generated::GenericResponse;

use super::ErrorResponse;

use crate::dev_log;
