//! # VSCodeAPI::commands::executeCommand: the commands.executeCommand tile
//!
//! ## Contract
//!
//! - `TILE`: `Mountain/VSCodeAPI/commands/executeCommand`.
//! - `SURFACE`: `VSCodeAPI/commands/executeCommand`.
//! - `EVIDENCE`: the borrowed Mountain source rows (file, symbol, line).
//! - `Resolve(Args) -> Result<String, String>`: parses JSON call arguments
//!   (`{"command": id, "args": args}`, `{"commandId": id, "arguments": args}`
//!   or `[id, args]`) and returns the execute instruction
//!   `{"provider":"Command:ExecuteCommand","command":id,"args":args,"fallback":
//!   {"target":"ExtHostCommands","method":"ExecuteContributedCommand","params":
//!   [id,args],"timeoutMs":30000}}`.
//! - `Tile` implements `Generated::Index::Contract::Surface` under
//!   `Water_Generated`: `Handle(Args)` delegates to `Resolve`.
//! - Refuses non-JSON `Args` with `Invalid_Args:` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Pure decision only: it does not run the executor nor proxy to Cocoon; the
//!   caller owns `RunTime.Environment` and performs both.
//! - `Handle` and `Tile` exist only with `Water_Generated`.
//!
//! Because: borrowed from
//! `Configuration/Source/Track/Effect/CreateEffectForRequest/Commands.rs:
//! 76-135` (`CreateEffect`, `executeCommand` arm: id/args extraction and the
//! `CommandNotFound` fallback to Cocoon
//! `ExtHostCommands.ExecuteContributedCommand` with a 30 s timeout) and
//! `Configuration/Source/Command/Relay.rs:53` (`ICommandService.
//! executeCommand`).

use serde_json::{Value, json};

/// Tile id.
pub const TILE:&str = "Mountain/VSCodeAPI/commands/executeCommand";

/// Matched VS Code surface.
pub const SURFACE:&str = "VSCodeAPI/commands/executeCommand";

/// Match kind.
pub const MATCH:&str = "exact";

/// Borrowed Mountain source rows for this tile (file, symbol, line).
pub const EVIDENCE:[&str; 2] = [
	"Configuration/Source/Track/Effect/CreateEffectForRequest/Commands.rs:76 CreateEffect executeCommand arm (id/args + CommandNotFound fallback)",

	"Configuration/Source/Command/Relay.rs:53 ICommandService.executeCommand",
];

/// The provider symbol the execute instruction targets.
pub const PROVIDER:&str = "Command:ExecuteCommand";

/// The fallback target when Mountain's registry answers `CommandNotFound`.
pub const FALLBACK_TARGET:&str = "ExtHostCommands";

/// The fallback method invoked on the Cocoon extension host.
pub const FALLBACK_METHOD:&str = "ExecuteContributedCommand";

/// The fallback timeout in milliseconds.
pub const FALLBACK_TIMEOUT_MS:u64 = 30_000;

/// Extracts `(command id, args)` from JSON call arguments.
fn Parts_Of(Args:&Value) -> (String, Value) {

	match Args {
		Value::Object(Object) => {
			let ID = Object
				.get("command")
				.or_else(|| Object.get("commandId"))
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let Args = Object
				.get("args")
				.or_else(|| Object.get("arguments"))
				.cloned()
				.unwrap_or(Value::Null);

			(ID, Args)
		},

		Value::Array(Items) => {
			let ID =
				Items.first().and_then(Value::as_str).unwrap_or("").to_string();

			let Args = Items.get(1).cloned().unwrap_or(Value::Null);

			(ID, Args)
		},

		_ => (String::new(), Value::Null),
	}
}

/// The pure execute-command instruction for one call.
///
/// # Errors
///
/// Returns `Invalid_Args:` for non-JSON `Args`.
pub fn Resolve(Args:&str) -> Result<String, String> {

	let Parsed:Value = serde_json::from_str(Args)
		.map_err(|Error| format!("Invalid_Args:{}", Error))?;

	let (ID, CommandArgs) = Parts_Of(&Parsed);

	Ok(json!({
		"args":CommandArgs,
		"command":ID,
		"fallback":{
			"method":FALLBACK_METHOD,
			"params":[ID, CommandArgs],
			"target":FALLBACK_TARGET,
			"timeoutMs":FALLBACK_TIMEOUT_MS,
		},
		"provider":PROVIDER,
	})
	.to_string())
}

/// Tile implementation of the generated `Surface` contract.
#[cfg(feature = "Water_Generated")]
pub struct Tile;

#[cfg(feature = "Water_Generated")]
impl crate::Generated::Index::Contract::Surface for Tile {

	const TILE:&'static str = self::TILE;

	const SURFACE:&'static str = self::SURFACE;

	fn Handle(&self, Args:&str) -> Result<String, String> { Resolve(Args) }
}
