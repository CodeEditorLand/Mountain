//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::LocalPTY::LocalPTYCreateProcess: id-only reply
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: calls
//!   `TerminalCreate` with `waitForStart: true` injected into the options
//!   object and returns its `id` as a bare JSON number.
//! - `MUST` set `waitForStart: true` so the provider buffers PTY output until
//!   `localPty:start` replays it, after the workbench has registered the PTY.
//! - Refuses a response without a positive id when `id` is absent or not a
//!   positive integer (mechanism: `Result` via `Err(format!(...))`).
//! - Refuses create failures by propagating the `TerminalCreate` error
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not spawn a terminal itself; it delegates to `TerminalCreate`.
//! - Does not repair or retry a missing id; it surfaces an error instead.

/// Creates a terminal and returns only its positive integer id.
///
/// # Errors
///
/// Returns `Err` when `TerminalCreate` fails or its response has no positive
/// id.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	mut Arguments:Vec<Value>,
) -> Result<Value, String> {

	// The workbench inserts the `LocalPty` into `_ptys` only after this RPC
	// resolves, so PTY output emitted before `localPty:start` would be dropped
	// by its `onProcessData` handler (`_ptys.get(id)?.handleData(...)`). Ask
	// the provider to buffer output until `Local_PTY_Start` replays it.
	NormalizeCreateArguments(&mut Arguments);

	match TerminalCreate(RunTime, Arguments).await {
		Ok(Response) => {
			match M!(Response |> Key("id") |> Numbered) {
				Some(TerminalID) if TerminalID > 0 => {
					Ok(serde_json::json!(TerminalID))
				},

				Some(_) | None => {
					// Defensive: if `CreateTerminal` returned without a usable
					// id (shape drift or
					// `GetNextTerminalIdentifier` regression),
					// surface an error so the workbench binds `LocalPTY(0,
					// ...)` and every subsequent `_proxy.input(0, data)` fails
					// loudly.
					dev_log!(
						"terminal",

						"error: [localPty:createProcess] CreateTerminal \
						 returned no usable id; response={:?}",
						Response
					);

					Err(format!(
						"localPty:createProcess: CreateTerminal returned no \
						 terminal id (response={})",
						Response
					))
				},
			}
		},

		Err(Error) => Err(Error),
	}
}

/// Merges the workbench's positional `localPty:createProcess` arguments into
/// the options object `TerminalStateDTO::Create` reads.
///
/// The workbench sends:
/// `[shellLaunchConfig, cwd, cols, rows, unicodeVersion, env, executableEnv,
/// options, shouldPersist, workspaceId, workspaceName]`. `shellLaunchConfig`
/// carries `executable`/`args` (translated by the provider) and may carry its
/// own `cwd`/`env`; `cwd` and `env` are otherwise separate positional
/// arguments. This handler folds them into the options object so task
/// terminals get their working directory and environment.
fn NormalizeCreateArguments(Arguments:&mut Vec<Value>) {

	let CwdArgument = Arguments
		.get(1)
		.and_then(Value::as_str)
		.filter(|Text| !Text.is_empty())
		.map(str::to_string);

	let EnvironmentArgument =
		Arguments.get(5).and_then(Value::as_object).cloned();

	let Some(Value::Object(Options)) = Arguments.get_mut(0) else {
		return;
	};

	let HasCwd = Options
		.get("cwd")
		.and_then(Value::as_str)
		.map(|Text| !Text.is_empty())
		.unwrap_or(false);

	if !HasCwd {
		if let Some(Cwd) = CwdArgument {
			Options.insert("cwd".to_string(), Value::String(Cwd));
		}
	}

	let mut MergedEnvironment = serde_json::Map::new();

	if let Some(Base) = EnvironmentArgument {
		for (Key, Raw) in Base {
			let Entry = match Raw {
				Value::String(Text) => Value::String(Text),

				Value::Null => Value::Null,

				Other => Value::String(Other.to_string()),
			};

			MergedEnvironment.insert(Key, Entry);
		}
	}

	if let Some(Value::Object(Local)) = Options.get("env").cloned() {
		for (Key, Raw) in Local {
			let Entry = match Raw {
				Value::String(Text) => Value::String(Text),

				Value::Null => Value::Null,

				Other => Value::String(Other.to_string()),
			};

			MergedEnvironment.insert(Key, Entry);
		}
	}

	if !MergedEnvironment.is_empty() {
		Options.insert("env".to_string(), Value::Object(MergedEnvironment));
	}

	Options.insert("waitForStart".to_string(), Value::Bool(true));
}

use std::sync::Arc;

use serde_json::Value;

use crate::{
	IPC::WindServiceHandlers::Native::Terminal::Session::TerminalCreate::Fn as TerminalCreate,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
