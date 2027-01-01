//! # GenericRequest::Commands::ExecuteCommand: run a command and return its value
//!
//! ## Contract
//!
//! - `Fn(<RequestID>, <Params>, <Environment>) -> Response<GenericResponse>`:
//!   delegates `commandID`/`arguments` extraction to the
//!   `VSCodeAPI/commands/executeCommand` tile
//!   (`VSCodeAPI::commands::executeCommand::Effect::Resolve::Fn(&
//!   params_json)`), runs the named command, and returns its value.
//! - `MUST` wrap the command's return value as `{ "result": <value> }` for the
//!   object shape, and return the value unchanged for the MainThread positional
//!   shape `[id, args, retry]` (mechanism: `match`).
//! - `MUST` pass the whole extracted `args` value for both the MainThread
//!   positional shape and the legacy object shape (mechanism: `match`); an
//!   array is passed through unchanged so multi-argument calls keep every
//!   argument.
//! - Decodes the tile instruction through `Hosted::Boundary::Decode::Fn` with
//!   the shared default bounds; a malformed, empty or boundary-rejected
//!   instruction becomes `null` (explicit typed default policy), preserving the
//!   previous `unwrap_or(Value::Null)` fallback.
//! - Refuses a command failure: returns `FileSystem::Err::Fn` with code
//!   `-32000` and the error text (mechanism: `match`).
//!
//! ## Limits
//!
//! - A missing `commandID` defaults to `""` (tile `Resolve` returns the empty
//!   string for an absent/non-string id).

/// Execute a registered command by `commandID` and wrap its value in `result`.
pub async fn Fn(
	RequestID:u64,

	Params:Value,

	Environment:&MountainEnvironment,
) -> Response<GenericResponse> {

	let MainThreadShape = Params.is_array();

	let Params_JSON =
		serde_json::to_string(&Params).unwrap_or_else(|_| "{}".to_string());

	let Instruction = crate::Tile::Layer::Dispatch::Fn(
		crate::VSCodeAPI::commands::executeCommand::Contract::SURFACE::Const,

		&Params_JSON,
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Limit = Hosted::Boundary::Limit::Default();

	let Parsed:Value = Hosted::Boundary::Decode::Fn(&Instruction, &Limit)
		.unwrap_or(Value::Null);

	let CommandID = M!(Owned(Parsed, "command", ""));

	// The tile normalizes both shapes to `args`: for the MainThread positional
	// form it is the full second element (the argument array), and for the
	// legacy object form it is the whole `arguments` value. Forward it
	// unchanged; taking only the first element here truncated multi-argument
	// calls such as `setContext`.
	let Argument = M!(Valued(Parsed, "args"));

	match Environment.ExecuteCommand(CommandID, Argument).await {
		Ok(V) => {
			match MainThreadShape {
				true => super::super::FileSystem::Ok::Fn(RequestID, &V),

				false => {
					super::super::FileSystem::Ok::Fn(
						RequestID,

						&json!({ "result": V }),
					)
				},
			}
		},

		Err(Error) => {
			super::super::FileSystem::Err::Fn(
				RequestID,

				-32000,

				Error.to_string(),
			)
		},
	}
}

use serde_json::{Value, json};

use tonic::Response;

use Common::Command::{Executor, Executor::CommandExecutor as _};

use Vine::Generated::GenericResponse;

use crate::Environment::MountainEnvironment::MountainEnvironment;
