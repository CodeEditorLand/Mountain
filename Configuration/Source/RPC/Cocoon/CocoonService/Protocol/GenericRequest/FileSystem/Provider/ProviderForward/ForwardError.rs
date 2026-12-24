//! # GenericRequest::FileSystem::Provider::ProviderForward::ForwardError: labelled error response

use tonic::Response;
use Vine::Generated::GenericResponse;

/// Builds a `-32000` error response labelled with `Operation`.
pub fn Fn(
	RequestID:u64,

	Operation:&str,

	Message:String,
) -> Response<GenericResponse> {
	super::super::super::Err::Fn(
		RequestID,
		-32000,
		format!("{}: {}", Operation, Message),
	)
}
