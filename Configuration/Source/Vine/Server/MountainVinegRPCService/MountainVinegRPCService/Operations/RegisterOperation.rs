//! # LibraryMountain::Vine::Server::MountainVinegRPCService::MountainVinegRPCService::Operations::RegisterOperation: track in-flight request
//!
//! ## Contract
//!
//! - `RegisterOperation(&self, request_id) -> CancellationToken`: registers an
//!   operation for potential cancellation and returns its token.
//!
//! ## Limits
//!
//! - Callers must unregister on success and error paths.

impl MountainVinegRPCServiceMountainVinegRPCService {

	/// Registers an operation for potential cancellation.
	/// Call this only from handlers that will also call UnregisterOperation
	/// on both the success and error completion paths.
	/// # Parameters
	/// - `request_id`: The request identifier for the operation
	/// # Returns
	/// A cancellation token that can be used to cancel the operation
	pub async fn RegisterOperation(
		&self,

		request_id:u64,
	) -> tokio_util::sync::CancellationToken {
		let token = tokio_util::sync::CancellationToken::new();

		let _ = self.ActiveOperations.insert(request_id, token.clone());

		dev_log!(
			"grpc",

			"[MountainVinegRPCService] Registered operation {} for \
			 cancellation",
			request_id
		);

		token
	}
}

use super::super::MountainVinegRPCServiceMountainVinegRPCService;

use crate::dev_log;
