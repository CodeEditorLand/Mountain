//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Response::CreateSuccessResponse: success response
//!
//! ## Contract
//!
//! - `CreateSuccessResponse(RequestIdentifier, result) -> GenericResponse`:
//!   creates a successful JSON-RPC response.
//!
//! ## Limits
//!
//! - Serialization failure logs and maps to `-32603` via `CreateErrorResponse`.

impl MountainVinegRPCServiceMountainVinegRPCService {

	/// Creates a successful JSON-RPC response.
	pub(in super::super) fn CreateSuccessResponse(
		RequestIdentifier:u64,

		result:&Value,
	) -> GenericResponse {
		let result_bytes = M!(Take_Ok(serde_json::to_vec(result), bytes, e, {
			dev_log!(
				"grpc",

				"error: [MountainVinegRPCService] Failed to serialize result: \
				 {}",
				e
			);

			return Self::CreateErrorResponse(
				RequestIdentifier,

				-32603,

				"Failed to serialize response".to_string(),

				None,
			);
		}));

		GenericResponse {
			error:None,

			request_identifier:RequestIdentifier,

			result:result_bytes,
		}
	}
}

use serde_json::Value;

use Vine::Generated::GenericResponse;

use super::super::MountainVinegRPCServiceMountainVinegRPCService;

use crate::dev_log;
