//! Cancel an in-flight Mountain-originated operation by request id. Looks
//! up the cancellation token in `Service.ActiveOperations` and fires it.
use tonic::{Response, Status};
use ::Vine::Generated::{CancelOperationRequest, Empty};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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
		.read()
		.await
		.get(&Request.request_identifier_to_cancel)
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
