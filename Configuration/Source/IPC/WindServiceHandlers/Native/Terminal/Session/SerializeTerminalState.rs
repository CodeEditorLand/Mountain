//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::SerializeTerminalState: snapshot active terminals
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: returns the JSON
//!   string `{"version":1,"state":[ISerializedTerminalState...]}` that VS
//!   Code's `LocalTerminalBackend.persistTerminalState` stores in workspace
//!   storage and `_deserializeTerminalState` reads on the next session.
//! - `Arguments[0]` is the optional list of persistent terminal ids the
//!   workbench wants serialized; a non-array argument serializes every native
//!   terminal.
//! - Each entry carries `shellLaunchConfig`, full `processDetails`,
//!   `processLaunchConfig`, `unicodeVersion`, a replay event containing the
//!   terminal's bounded output buffer and a shared `timestamp`.
//! - `MUST` return an empty `state` array when no matching terminals exist.
//!
//! ## Limits
//!
//! - Replays the raw VT output buffer rather than an xterm-normalized snapshot.
//! - Extension custom-PTY terminals have no native PTY and are skipped.

/// Serializes active native terminals into the cross-version persisted state.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let NowMs = std::time::SystemTime::now()
		.duration_since(std::time::UNIX_EPOCH)
		.map(|D| D.as_millis() as u64)
		.unwrap_or(0);

	let RequestedIDs:Option<Vec<u64>> = match Arguments.first() {
		Some(Value::Array(Items)) => {
			Some(Items.iter().filter_map(Value::as_u64).collect())
		},

		_ => None,
	};

	let mut Serialized:Vec<Value> = Vec::new();

	let All = RunTime.Environment.ApplicationState.Feature.Terminals.GetAll();

	let mut Entries:Vec<(u64, _)> = All.into_iter().collect();

	// `GetAll` collects into a `HashMap`; sort by id to keep the default
	// `BBTreeMap` ascending scan order in the serialized array.
	Entries.sort_by_key(|(TerminalID, _)| *TerminalID);

	for (TerminalID, State) in Entries {
		if IsExtensionTerminal(TerminalID) {
			continue;
		}

		if let Some(IDs) = &RequestedIDs {
			if !IDs.contains(&TerminalID) {
				continue;
			}
		}

		#[cfg(not(feature = "ReactorTerminal"))]
		let Buffered = crate::Environment::Runtime::TerminalProvider::Output::Fn::ForTerminal(TerminalID);

		#[cfg(feature = "ReactorTerminal")]
		let Buffered = crate::Environment::Runtime::TerminalProvider::Output::Fn::ForTerminal(TerminalID).await;

		let ReplayBytes = match &State.ReplaySeed {
			Some(Seed) => {
				let mut Combined = Seed.clone();

				Combined.extend_from_slice(&Buffered);

				Combined
			},

			None => Buffered,
		};

		let CWD = State.GetWorkingDirectory();

		let Environment =
			State.EnvironmentVariables.clone().unwrap_or_default();

		let Nonce = State.ShellIntegrationNonce.clone();

		Serialized.push(json!({
			"id": TerminalID,
			"processDetails": TerminalProcessDetails(&State, false, "", ""),
			"processLaunchConfig": {
				"env": Environment,
				"executableEnv": {},
				"options": {
					"environmentVariableCollections": Value::Null,
					"isScreenReaderOptimized": false,
					"shellIntegration": {
						"enabled": true,
						"nonce": Nonce,
						"suggestEnabled": false,
					},
					"windowsUseConptyDll": false,
					"workspaceFolder": Value::Null,
				},
			},
			"replayEvent": TerminalReplayEvent(&State, &ReplayBytes),
			"shellLaunchConfig": {
				"args": State.ShellArguments.clone(),
				"cwd": CWD,
				"env": Environment.clone(),
				"executable": State.ShellPath.clone(),
				"name": State.Name.clone(),
			},
			"timestamp": NowMs,
			"unicodeVersion": "11",
		}));
	}

	let Serialized = serde_json::to_string(&json!({
		"state": Serialized,
		"version": 1,
	}))
	.map_err(|Error| Error.to_string())?;

	Ok(Value::String(Serialized))
}

use std::sync::Arc;

use serde_json::{Value, json};

use super::{
	TerminalProcessDetails::Fn as TerminalProcessDetails,
	TerminalReplayEvent::Fn as TerminalReplayEvent,
};

use crate::{
	Environment::Runtime::TerminalProvider::Extensions::IsExtensionTerminal::Fn as IsExtensionTerminal,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
