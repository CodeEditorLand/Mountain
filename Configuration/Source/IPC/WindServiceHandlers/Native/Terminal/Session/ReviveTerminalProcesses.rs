//! # LibraryMountain::IPC::WindServiceHandlers::Native::Terminal::Session::ReviveTerminalProcesses: respawn saved terminals
//!
//! ## Contract
//!
//! - `Fn(<RunTime>, <Arguments>) -> Result<Value, String>`: reads the
//!   `ISerializedTerminalState[]` array from `Arguments[1]` (the upstream
//!   `(workspaceId, state, locale)` RPC shape; `Arguments[0]` as an array is
//!   also accepted), respawns each entry through `CreateTerminal` with the
//!   saved executable, args, cwd, env and dimensions, and records old-to-new id
//!   mappings in `RevivedIDMap`.
//! - Copies the saved `replayEvent.events[0].data` into the revived terminal's
//!   `ReplaySeed` and records `RestoredFromID`, so the next `localPty:start`
//!   replays the persisted history before the new shell's output.
//! - `MUST` skip entries with an empty `shellLaunchConfig.executable`.
//! - Refuses non-array, missing or empty arguments by returning `null`.
//!
//! ## Limits
//!
//! - Never returns `Err`; per-terminal create failures are logged and the
//!   overall call returns `null`.
//! - Does not remove stale `RevivedIDMap` entries; the lookup path consumes
//!   them.

/// Respawns serialized terminals, preserving their replay history.
pub async fn Fn(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:Vec<Value>,
) -> Result<Value, String> {

	let States:Vec<Value> =
		match Arguments.get(1).or_else(|| Arguments.first()).and_then(|Each| {
			match Each {
				Value::Array(Array) => Some(Array.clone()),

				_ => None,
			}
		}) {
			Some(Array) => Array,

			None => {
				dev_log!(
					"terminal",

					"warn: [ReviveTerminalProcesses] unexpected argument shape: \
				 {:?}",
					Arguments.first()
				);

				return Store::Foundation::Discard::Ack::Fn(
					Store::Foundation::Discard::Reason::DiscardReasonRow::New(
						"Terminal:ReviveTerminalProcesses",
					),
				);
			},
		};

	if States.is_empty() {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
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

		let CWD = M!(Config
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

		let FirstEvent = State
			.get("replayEvent")
			.and_then(|Event| Event.get("events"))
			.and_then(Value::as_array)
			.and_then(|Events| Events.first());

		let Columns = FirstEvent
			.and_then(|Event| Event.get("cols"))
			.and_then(Value::as_u64)
			.map(|Number| Number.min(u16::MAX as u64) as u16)
			.unwrap_or(80)
			.max(1);

		let Rows = FirstEvent
			.and_then(|Event| Event.get("rows"))
			.and_then(Value::as_u64)
			.map(|Number| Number.min(u16::MAX as u64) as u16)
			.unwrap_or(24)
			.max(1);

		let Seed = FirstEvent
			.and_then(|Event| Event.get("data"))
			.and_then(Value::as_str)
			.map(|Text| Text.as_bytes().to_vec())
			.unwrap_or_default();

		let Environment = Config.get("env").cloned().unwrap_or(Value::Null);

		let mut Options = json!({
			"cols": Columns,
			"cwd": CWD,
			"name": Name,
			"rows": Rows,
			"shellArgs": ShellArgs,
			"shellPath": Executable,
			// Revived terminals are attached and then `localPty:start`ed by
			// the workbench after `_ptys.set(newId, pty)`. Gate output until
			// that start so the shell's early prompt/DSR query is not dropped.
			"waitForStart": true,
		});

		if Environment.is_object() {
			if let Some(Object) = Options.as_object_mut() {
				Object.insert("env".to_string(), Environment);
			}
		}

		let OldID = M!(State |> Key("id") |> Numbered |> Default);

		match RunTime.Environment.CreateTerminal(Options).await {
			Ok(Response) => {
				let NewID = M!(Response |> Key("id") |> Numbered |> Default);

				if NewID != 0 {
					if let Some(mut Restored) = RunTime
						.Environment
						.ApplicationState
						.Feature
						.Terminals
						.ReadTerminal(NewID, Clone::clone)

					{
						Restored.Columns = Columns;

						Restored.Rows = Rows;

						Restored.RestoredFromID = OldID;

						Restored.ReplaySeed =
							if Seed.is_empty() { None } else { Some(Seed) };

						#[cfg(not(feature = "ReactorTerminalState"))]
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.Terminals
							.AddOrUpdate(NewID, Restored);

						#[cfg(feature = "ReactorTerminalState")]
						RunTime
							.Environment
							.ApplicationState
							.Feature
							.Terminals
							.AddOrUpdate(NewID, Restored)
							.await;
					}
				}

				dev_log!(
					"terminal",

					"[ReviveTerminalProcesses] revived terminal old_id={} \
					 new_id={}",
					OldID,

					NewID
				);

				if OldID != 0 && NewID != 0 {
					#[cfg(not(feature = "ReactorTerminalState"))]
					// swallow-policy: justified: revived-map insert returns the
					// replaced id; not a failure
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
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"Terminal:ReviveTerminalProcesses",
		),
	)
}

use std::sync::Arc;

use Common::Services::Surface::Terminal::Provider::TerminalProviderTrait as _;

use serde_json::{Value, json};

use crate::{
	RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime,
	dev_log,
};
