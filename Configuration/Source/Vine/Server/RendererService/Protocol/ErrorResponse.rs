//! # LibraryMountain::Vine::Server::RendererService::Protocol::ErrorResponse: error response builder
//!
//! ## Contract
//!
//! - `Fn(RequestIdentifier, Code, Message, Data) -> GenericResponse`: builds a
//!   JSON-RPC error response.
//!
//! ## Limits
//!
//! - `Data` defaults to an empty byte vector; result is empty.

/// Builds a JSON-RPC error response.
pub(in super::super) fn Fn(
	RequestIdentifier:u64,

	Code:i32,

	Message:String,

	Data:Option<Vec<u8>>,
) -> GenericResponse {
	GenericResponse {
		error:Some(RpcError {
			code:Code,
			data:Data.unwrap_or_default(),
			message:Message,
		}),

		request_identifier:RequestIdentifier,

		result:Vec::new(),
	}
}

use Vine::Generated::{GenericResponse, RpcError as RpcError};
