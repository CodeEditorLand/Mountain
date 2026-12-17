//! # Mountain::IPC::WindServiceHandlers::Terminal::ReviveTerminalProcesses
//!
//! ## What this is
//!
//! Wire method `localPty:reviveTerminalProcesses`: respawns each serialised
//! terminal (arguments 0 array of `{id, shellLaunchConfig, processDetails}`)
//! through `CreateTerminal` and records the old→new id mapping in
//! `RevivedIDMap` for `getRevivedPtyNewID`.
//!
//! ## What it refuses
//!
//! - Non-array/empty arguments: `null`; entries with an empty `executable`:
//!   skipped; per-terminal failures: logged.

use std::sync::Arc;

use CommonLibrary::{Terminal, Terminal::Provider::Trait as _};
use serde_json::{Value, json};

use crate::{RunTime::ApplicationRunTime::ApplicationRunTime, dev_log};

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

			return Ok(Value::Null);
		},

		None => return Ok(Value::Null),
	};

	if States.is_empty() {
		return Ok(Value::Null);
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
			"shellPath": Executable,
			"shellArgs": ShellArgs,
			"cwd":       Cwd,
			"name":      Name,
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

				// Store the old→new mapping so `getRevivedPtyNewID` can
				// return it when the workbench remaps its internal `_ptys`
				// table. The entry is consumed (popped) on first lookup to
				// keep the map small across multiple reloads.
				if OldID != 0 && NewID != 0 {
					let _ = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.RevivedIDMap
						.insert(OldID, NewID);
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

	Ok(Value::Null)
}
