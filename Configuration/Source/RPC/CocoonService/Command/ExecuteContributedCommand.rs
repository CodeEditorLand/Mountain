//! # Mountain::RPC::CocoonService::Command::ExecuteContributedCommand
//!
//! ## What this is
//!
//! Looks up a contributed command and executes it: marshals the first protobuf
//! `argument` oneof (string/int/bool/JSON bytes) into `serde_json::Value`,
//! returns the result as bytes, or an `RpcError` with code `-32000` on failure.
//!
//! ## What it refuses
//!
//! - Nothing at gRPC level: execution errors are encoded in the response.
use CommonLibrary::Command::{Executor, Executor::Trait as _};
use serde_json::json;
use tonic::{Response, Status};
use ::Vine::Generated::{
	ExecuteCommandRequest,
	ExecuteCommandResponse,
	RpcError,
	argument,
	execute_command_response,
};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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

	match Service.environment.ExecuteCommand(Request.command_id, Argument).await
	{
		Ok(Value) => {
			let Bytes = M!(serde_json::to_vec(&Value) |> Default);

			Ok(Response::new(ExecuteCommandResponse {
				result:Some(execute_command_response::Result::Value(Bytes)),
			}))
		},

		Err(Error) => {
			let Bytes = M!(serde_json::to_vec(&Error.to_string()) |> Default);

			Ok(Response::new(ExecuteCommandResponse {
				result:Some(execute_command_response::Result::Error(
					RpcError {
						code:-32000,
						message:Error.to_string(),
						data:Bytes,
					},
				)),
			}))
		},
	}
}
