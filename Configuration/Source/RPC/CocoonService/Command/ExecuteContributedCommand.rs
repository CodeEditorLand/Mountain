//! # LibraryMountain::RPC::CocoonService::Command::ExecuteContributedCommand: command execution
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only
//!   those, so no live path calls this module. Retained as legacy reference
//!   until removal; any `sky://` emit in it remains listed in
//!   `SkyChannels.ts` `EmittedFrom` because that provenance is a syntactic
//!   scan.
//!
//! ## Contract
//!
//! - `Fn(<Service>, <Request>) -> Result<Response<ExecuteCommandResponse>,
//!   Status>`: converts the first protobuf argument (string, int, bool or JSON
//!   bytes) to `serde_json::Value`, executes `Request.command_id` via
//!   `Environment.ExecuteCommand`, and returns the JSON-encoded result or an
//!   `RpcError { code: -32000 }`.
//! - `MUST` encode execution errors in the response rather than returning a
//!   gRPC `Status`.
//! - `MUST NOT` pass more than the first argument to the executor.
//!
//! ## Limits
//!
//! - Ignores arguments after the first.
//! - Does not validate that the command exists; `Environment.ExecuteCommand`
//!   owns resolution and its error becomes the `RpcError` message.
use Common::Command::{Executor, Executor::Trait as _};
use serde_json::json;
use tonic::{Response, Status};
use Vine::Generated::{
	ExecuteCommandRequest,
	ExecuteCommandResponse,
	RpcError,
	argument,
	execute_command_response,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Executes a contributed command with its first argument decoded to JSON.
///
/// Returns `Ok` on every path; failures are encoded in the response.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:ExecuteCommandRequest,
) -> Result<Response<ExecuteCommandResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Executing command '{}' with {} arguments",
		Request.command_id,
		Request.arguments.len()
	);

	for (Index, Argument) in Request.arguments.iter().enumerate() {
		dev_log!(
			"cocoon",
			"[CocoonService] Argument {}: {:?}",
			Index,
			Argument
		);
	}

	let Argument:serde_json::Value = Request
		.arguments
		.first()
		.and_then(|A| A.value.as_ref())
		.map(|V| {
			match V {
				argument::Value::StringValue(S) => json!(S),
				argument::Value::IntValue(I) => json!(I),
				argument::Value::BoolValue(B) => json!(B),
				argument::Value::BytesValue(Bytes) => {
					serde_json::from_slice(Bytes)
						.unwrap_or(serde_json::Value::Null)
				},
			}
		})
		.unwrap_or(serde_json::Value::Null);

	match Service.Environment.ExecuteCommand(Request.command_id, Argument).await
	{
		Ok(Value) => {
			Ok(Response::new(ExecuteCommandResponse {
				result:Some(execute_command_response::Result::Value(
					M!(serde_json::to_vec(&Value) |> Default),
				)),
			}))
		},

		Err(Error) => {
			Ok(Response::new(ExecuteCommandResponse {
				result:Some(execute_command_response::Result::Error(
					RpcError {
						code:-32000,
						data:M!(serde_json::to_vec(&Error.to_string()) |> Default),
						message:Error.to_string(),
					},
				)),
			}))
		},
	}
}
