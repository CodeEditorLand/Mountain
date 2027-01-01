//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Commands::Invocation::CommandInvocationOf: command invocation parser
//!
//! ## Contract
//!
//! - `Fn(&Value) -> CommandInvocation::CommandsCommandInvocation`: extracts the
//!   command invocation from `Parameters` through the shared
//!   `VSCodeAPI/commands/executeCommand` tile.
//!
//! ## Limits
//!
//! - Falls back to an empty instruction and `null` fields when the tile or JSON
//!   parse fails.

/// Extracts the command invocation from `Parameters` through the shared
/// `VSCodeAPI/commands/executeCommand` tile.
pub(crate) fn Fn(
	Parameters: &Value,
) -> super::super::CommandInvocation::CommandsCommandInvocation {
	let Params_JSON =
		serde_json::to_string(Parameters).unwrap_or_else(|_| "{}".to_string());

	let Instruction = crate::Tile::Layer::Dispatch::Fn(
		crate::VSCodeAPI::commands::executeCommand::Contract::SURFACE::Const,
		&Params_JSON,
	)
	.unwrap_or_else(|_| "{}".to_string());

	let Parsed: Value =
		serde_json::from_str(&Instruction).unwrap_or(Value::Null);

	let CommandID =
		Parsed.get("command").and_then(Value::as_str).unwrap_or("").to_string();

	let Args = Parsed.get("args").cloned().unwrap_or(Value::Null);

	let Fallback = Parsed.get("fallback").cloned().unwrap_or(Value::Null);

	let FallbackParams = Fallback
		.get("params")
		.cloned()
		.unwrap_or_else(|| json!([CommandID.clone(), Args.clone()]));

	let FallbackTimeout =
		Fallback.get("timeoutMs").and_then(Value::as_u64).unwrap_or(30_000);

	super::super::CommandInvocation::CommandsCommandInvocation {
		Args,

		CommandID,

		FallbackMethod: Fallback
			.get("method")
			.and_then(Value::as_str)
			.unwrap_or("ExecuteContributedCommand")
			.to_string(),

		FallbackParams,

		FallbackTimeout,
	}
}

use serde_json::{Value, json};
