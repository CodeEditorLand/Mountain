//! # LibraryMountain::RPC::CocoonService::Command::RegisterCommand: command registration
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<Empty>, Status>`: registers
//!   `Request.command_id` for `Request.extension_id` with the Mountain command
//!   executor and replies `Empty`.
//! - Refuses a registration failure by logging a warning and still returning
//!   `Empty` (mechanism: `match` on the `Result`).
//!
//! ## Limits
//!
//! - Does not report failure to the caller; gRPC always sees `Ok(Empty)`.
//! - Does not validate the command id or title.
use Common::Command::{Executor, Executor::Trait as _};

use tonic::{Response, Status};

use Vine::Generated::{Empty, RegisterCommandRequest};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Registers a Cocoon-contributed command and replies `Empty`.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:RegisterCommandRequest,
) -> Result<Response<Empty>, Status> {

	dev_log!(
		"cocoon",

		"[CocoonService] Registering command '{}' from extension '{}'",

		Request.command_id,

		Request.extension_id
	);

	match Service
		.Environment
		.RegisterCommand(
			Request.extension_id.clone(),

			Request.command_id.clone(),
		)
		.await
	{
		Ok(()) => {
			dev_log!(
				"cocoon",

				"[CocoonService] Command registered: id={}, title={:?}",

				Request.command_id,

				Request.title
			)
		},

		Err(Error) => {
			dev_log!(
				"cocoon",

				"warn: [CocoonService] Failed to register command '{}': {:?}",

				Request.command_id,

				Error
			)
		},
	}

	Ok(Response::new(Empty {}))
}
