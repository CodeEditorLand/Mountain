//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Operations::UnregisterOperation: drop in-flight request
//!
//! ## Contract
//!
//! - `UnregisterOperation(&self, request_id)`: unregisters an operation after
//!   completion.
//!
//! ## Limits
//!
//! - Idempotent; removing an unknown id is a no-op.

impl MountainVinegRPCServiceMountainVinegRPCService {

	/// Unregisters an operation after completion.
	/// Must be called on both success and error paths for any operation
	/// that called RegisterOperation.
	/// # Parameters
	/// - `request_id`: The request identifier to unregister
	pub async fn UnregisterOperation(&self, request_id:u64) {
		self.ActiveOperations.remove(&request_id);

		dev_log!(
			"grpc",

			"[MountainVinegRPCService] Unregistered operation {}",

			request_id
		);
	}
}

use super::super::MountainVinegRPCServiceMountainVinegRPCService;

use crate::dev_log;
