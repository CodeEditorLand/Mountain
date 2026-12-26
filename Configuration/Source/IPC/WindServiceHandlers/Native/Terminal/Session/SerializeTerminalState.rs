//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::SerializeTerminalState: snapshot active terminals
//!
//! ## Contract
//!
//! - `Fn(<RunTime>) -> Result<Value, String>`: returns one
//!   `ISerializedTerminalState` object per active terminal with `id`,
//!   `shellLaunchConfig`, `processDetails`, `orphanQuestionReply: false`, empty
//!   `replayEvent` and a shared `timestamp`.
//! - `MUST` return an empty array when no terminals are active.
//!
//! ## Limits
//!
//! - Does not include terminal buffer contents; replay is handled separately.
//! - Ignores the result of the active-terminal scan.
//! - Uses one timestamp for every entry in the snapshot.
//! - Never returns `Err`.

/// Serializes all active terminals into `ISerializedTerminalState` objects.
pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {

	let NowMs = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|D| D.as_millis() as u64)
		.unwrap_or(0);

	let mut Serialized:Vec<Value> = Vec::new();

	let All = RunTime.Environment.ApplicationState.Feature.Terminals.GetAll();

	let mut Entries:Vec<(u64, _)> = All.into_iter().collect();

	// `GetAll` collects into a `HashMap`; sort by id to keep the default
	// `BBTreeMap` ascending scan order in the serialized array.
	Entries.sort_by_key(|(TerminalID, _)| *TerminalID);

	for (TerminalID, State) in Entries {
		let Cwd = State.GetWorkingDirectory();

		Serialized.push(json!({
			"id": TerminalID,
			// False means the orphan-question dialog was NOT shown;
			// revived terminals start fresh without a stale prompt.
			"orphanQuestionReply": false,
			"processDetails": {
				"cwd":   Cwd,
				"pid":   (State.OSProcessIdentifier.unwrap_or(0) as u64),
				"title": State.Name,
			},
			// Empty replay - the xterm buffer will be restored from the
			// output replay buffer separately via `sky:replay-events`.
			"replayEvent": { "events": [] },
			"shellLaunchConfig": {
				"args":       State.ShellArguments,
				"cwd":        Cwd,
				"executable": State.ShellPath,
				"name":       State.Name,
			},
			"timestamp": NowMs,
		}));
	}

	Ok(Value::Array(Serialized))
}

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::Struct as ApplicationRunTime;
