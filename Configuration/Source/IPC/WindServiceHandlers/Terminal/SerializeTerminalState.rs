//! # Mountain::IPC::WindServiceHandlers::Terminal::SerializeTerminalState
//!
//! ## What this is
//!
//! Serialises all active terminals to the `ISerializedTerminalState[]` shape VS
//! Code's `ILocalPtyService.serializeTerminalProcesses` requires before a
//! window reload: `id`, `shellLaunchConfig`, `processDetails`,
//! `orphanQuestionReply: false`, empty `replayEvent` and `timestamp`; runtime
//! handles are skipped.
//!
//! ## What it refuses
//!
//! - Nothing at this level: no active terminals yields an empty array.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

pub async fn Fn(RunTime:Arc<ApplicationRunTime>) -> Result<Value, String> {
	let NowMs = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|D| D.as_millis() as u64)
		.unwrap_or(0);

	let mut Serialized:Vec<Value> = Vec::new();

	let _ = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Terminals
		.ActiveTerminals
		.scan::<u64, ()>(.., |TerminalID, ArcState| {
			let State = ArcState.lock();

			let Cwd = State.GetWorkingDirectory();

			let PID = State.OSProcessIdentifier.unwrap_or(0) as u64;

			Serialized.push(json!({
				"id": TerminalID,
				// False means the orphan-question dialog was NOT shown;
				// revived terminals start fresh without a stale prompt.
				"orphanQuestionReply": false,
				"processDetails": {
					"cwd":   Cwd,
					"pid":   PID,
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

			std::ops::ControlFlow::Continue(())
		});

	Ok(Value::Array(Serialized))
}
