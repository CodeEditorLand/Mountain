//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::ReviveTerminalProcesses: respawn saved terminals
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: respawns each `{id,
//!   shellLaunchConfig, processDetails}` entry in the `Arguments[0]` array
//!   through `CreateTerminal` and records old-to-new id mappings in
//!   `RevivedIDMap` when both ids are non-zero.
//! - `MUST` skip entries with an empty `shellLaunchConfig.executable`.
//! - Refuses non-array, missing or empty arguments by returning `null`
//!   (mechanism: `match`/early return).
//! - Refuses per-terminal create failures by logging and continuing (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - Never returns `Err`; failures are logged and the overall call returns
//!   `null`.
//! - Does not verify that a respawned shell started successfully.
//! - Does not remove stale `RevivedIDMap` entries; the lookup path consumes
//!   them.

/// Respawns serialized terminals and records old-to-new id mappings.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let States:Vec<Value> = match Arguments.first() {
		Some(Value::Array(Array)) => Array.clone(),

		Some(Other) => {
			dev_log!(
				"terminal",

				"warn: [ReviveTerminalProcesses] unexpected argument shape: \
				 {:?}",
				Other
			);

			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"Terminal:ReviveTerminalProcesses",
				),
			);
		},

		None => {
			return Store::Foundation::Discard::Ack::Fn(
				Store::Foundation::Discard::Reason::Struct::New(
					"Terminal:ReviveTerminalProcesses",
				),
			);
		},
	};

	if States.is_empty() {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::Struct::New(
				"Terminal:ReviveTerminalProcesses",
			),
		);
	}

	dev_log!(
		"terminal",

		"[ReviveTerminalProcesses] reviving {} terminals",

		States.len()
	);

	for State in &States {
		let Config = M!(State |> Key("shellLaunchConfig") |> Clone |> Null);

		let Executable =
			M!(Config |> Key("executable") |> Texted |> Or("") |> Genic);

		if Executable.is_empty() {
			dev_log!(
				"terminal",

				"warn: [ReviveTerminalProcesses] skipping entry with empty \
				 executable"
			);

			continue;
		}

		let Cwd = M!(Config
			|> Key("cwd")
			|> Texted
			|> Map(str::to_string)
			|> Or_Else(|| M!(State
				|> Key("processDetails")
				|> Child("cwd")
				|> Texted
				|> Map(str::to_string)))
			|> Default);

		let Name = M!(Config
			|> Key("name")
			|> Texted
			|> Map(str::to_string)
			|> Or_Else(|| M!(State
				|> Key("processDetails")
				|> Child("title")
				|> Texted
				|> Map(str::to_string)))
			|> Or(String::from("terminal")));

		let ShellArgs:Vec<Value> = M!(Config
			|> Key("args")
			|> Listed
			|> Map(|A| A.clone())
			|> Default);

		let Options = json!({
			"cwd":       Cwd,
			"name":      Name,
			"shellArgs": ShellArgs,
			"shellPath": Executable,
			// Revived terminals are attached and then `localPty:start`ed by
			// the workbench after `_ptys.set(newId, pty)`. Gate output until
			// that start so the shell's early prompt/DSR query is not dropped.
			"waitForStart": true,
		});

		let OldID = M!(State |> Key("id") |> Numbered |> Default);

		match RunTime.Environment.CreateTerminal(Options).await {
			Ok(Response) => {
				let NewID = M!(Response |> Key("id") |> Numbered |> Default);

				dev_log!(
					"terminal",

					"[ReviveTerminalProcesses] revived terminal old_id={} \
					 new_id={}",
					OldID,

					NewID
				);

				// Store the old-to-new mapping so `getRevivedPtyNewID` can
				// return it when the workbench remaps its internal `_ptys`
				// table. The entry is consumed (popped) on first lookup to
				// keep the map small across multiple reloads.
				if OldID != 0 && NewID != 0 {
					#[cfg(not(feature = "ReactorTerminalState"))]
					let _ = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.with_revived(|Map| Map.insert(OldID, NewID));

					#[cfg(feature = "ReactorTerminalState")]
					RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.InsertRevivedID(OldID, NewID)
						.await;
				}
			},

			Err(Error) => {
				dev_log!(
					"terminal",

					"warn: [ReviveTerminalProcesses] failed to revive \
					 terminal old_id={}: {}",
					OldID,

					Error
				);
			},
		}
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::Struct::New(
			"Terminal:ReviveTerminalProcesses",
		),
	)
}

use std::sync::Arc;

use Common::{Terminal, Terminal::Provider::Trait as _};

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};
