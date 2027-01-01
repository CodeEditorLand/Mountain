//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Operations::UnregisterOperation: drop in-flight request
//!
//! ## Contract
//!
//! - `Unregister_Operation(Connection, RequestID)`: removes one in-flight
//!   operation from `Connection`.
//!
//! ## Limits
//!
//! - Idempotent; removing an unknown id is a no-op.

impl ServiceRendererService {
	/// Removes one in-flight operation from `Connection`.
	pub(in super::super) fn Unregister_Operation(
		Connection: &RendererConnection::ContractRendererConnection,

		RequestID: u64,
	) {
		Connection.ActiveOperations.remove(&RequestID);
	}
}

use super::super::{
	super::super::Contract::RendererConnection,
	ServiceRendererService,
};
