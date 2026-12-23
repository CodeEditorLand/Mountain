//! # LibraryMountain::RPC::CocoonService::Initialization::CancelOperation: cancel by request id
//!
//! ## Contract
//!
//! - Live path: `CocoonServiceImpl::cancel_operation` delegates the
//!   `CancelOperation` RPC to this handler.
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: fires the
//!   cancellation token registered under `Request.request_identifier_to_cancel`
//!   in `Service.ActiveOperations` when one exists.
//! - `MUST` reply `Ok(Empty)` for both a known and an unknown request id
//!   (mechanism: `match` arms both fall through to `Ok`).
//!
//! ## Limits
//!
//! - An unknown request id is only logged as a warning; it is not an error.
//! - Does not remove the entry from `ActiveOperations`; unregistration is the
//!   caller's job.
//! - Never returns `Err`.
use tonic::{Response, Status};
use Vine::Generated::{CancelOperationRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Cancel the operation registered under the request's id.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:CancelOperationRequest,
) -> Result<Response<Empty>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Cancel operation request: {}",
		Request.request_identifier_to_cancel
	);

	match Service
		.ActiveOperations
		.get_cloned(&Request.request_identifier_to_cancel)
	{
		Some(Token) => {
			dev_log!(
				"cocoon",
				"[CocoonService] Triggering cancellation token for operation \
				 {}",
				Request.request_identifier_to_cancel
			);

			Token.cancel();
		},

		None => {
			dev_log!(
				"cocoon",
				"warn: [CocoonService] No active operation found for \
				 cancellation: {}",
				Request.request_identifier_to_cancel
			);
		},
	}

	Ok(Response::new(Empty {}))
}
