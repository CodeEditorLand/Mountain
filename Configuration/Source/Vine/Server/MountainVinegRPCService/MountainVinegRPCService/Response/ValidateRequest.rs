//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Response::ValidateRequest: request validation
//!
//! ## Contract
//!
//! - `ValidateRequest(&self, request) -> Result<(), Status>`: refuses an empty
//!   or overlong method name and a parameter payload over 4 MB.
//!
//! ## Limits
//!
//! - Method-name limit comes from `ServiceConfig::MaxMethodNameLength::Const`.

impl MountainVinegRPCServiceMountainVinegRPCService {
	/// Validates a generic request before processing.
	///
	/// # Errors
	///
	/// Returns `Status::invalid_argument` for an empty or overlong method name
	/// and `Status::resource_exhausted` for a parameter payload over 4 MB.
	pub(in super::super) fn ValidateRequest(
		&self,

		request: &GenericRequest,
	) -> Result<(), Status> {
		if request.method.is_empty() {
			return Err(Status::invalid_argument(
				"Method name cannot be empty",
			));
		}

		if request.method.len() > ServiceConfig::MaxMethodNameLength::Const {
			return Err(Status::invalid_argument(format!(
				"Method name exceeds maximum length of {} characters",
				ServiceConfig::MaxMethodNameLength::Const
			)));
		}

		if request.parameter.len() > 4 * 1024 * 1024 {
			return Err(Status::resource_exhausted(
				"Request parameter size exceeds limit",
			));
		}

		Ok(())
	}
}

use tonic::Status;
use Vine::Generated::GenericRequest;

use super::super::{
	super::ServiceConfig,
	MountainVinegRPCServiceMountainVinegRPCService,
};
