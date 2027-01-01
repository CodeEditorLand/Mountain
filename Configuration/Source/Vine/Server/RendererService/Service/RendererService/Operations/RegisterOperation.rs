//! # LibraryMountain::Vine::Server::RendererService::Service::RendererService::Operations::RegisterOperation: track in-flight request
//!
//! ## Contract
//!
//! - `Register_Operation(Connection, RequestID) -> CancellationToken`:
//!   registers one in-flight operation on `Connection` and returns its
//!   cancellation token.
//!
//! ## Limits
//!
//! - Replaces any token already stored under `RequestID`.

impl ServiceRendererService {
	/// Registers one in-flight operation on `Connection` and returns its
	/// cancellation token.
	pub(in super::super) fn Register_Operation(
		Connection: &RendererConnection::ContractRendererConnection,

		RequestID: u64,
	) -> tokio_util::sync::CancellationToken {
		let Token = tokio_util::sync::CancellationToken::new();

		let _ = Connection.ActiveOperations.insert(RequestID, Token.clone());

		Token
	}
}

use super::super::{
	super::super::Contract::RendererConnection,
	ServiceRendererService,
};
