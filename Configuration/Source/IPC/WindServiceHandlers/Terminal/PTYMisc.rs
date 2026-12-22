//! # LibraryMountain::IPC::WindServiceHandlers::Terminal::PTYMisc: remaining localPty atoms
//!
//! ## Contract
//!
//! - `Get_Cwd(<RunTime>, <Arguments>) -> Result<Value, String>`: returns the
//!   process's live working directory via `lsof`, falling back to the recorded
//!   one, or `null` for an unknown id.
//! - `Get_Initial_Cwd(<RunTime>, <Arguments>) -> Result<Value, String>`:
//!   returns the terminal state's recorded working directory, or `null` for an
//!   unknown id.
//! - `Clear_Buffer(<Arguments>) -> Result<Value, String>`: drops the replay
//!   buffer for a positive id and returns `null`.
//! - `Send_Signal(<RunTime>, <Arguments>) -> Result<Value, String>`: sends
//!   `kill -s <Signal>` to the terminal's pid on Unix, or does nothing when the
//!   id or signal is missing.
//! - `Shutdown_All(<RunTime>) -> Result<Value, String>`: disposes every active
//!   terminal and returns `null`.
//! - `Acknowledge() -> Result<Value, String>`: returns `null` for detached-pty
//!   and WSL-only methods Mountain does not implement.
//! - `MUST NOT` guess a process for an unknown terminal id.
//! - Refuses an empty or missing signal by sending nothing (mechanism:
//!   `match`/early return).
//!
//! ## Limits
//!
//! - `Get_Initial_Cwd` reads `CurrentWorkingDirectory`, which `setCwd` can
//!   update; it is not guaranteed to remain the creation directory.
//! - `Get_Cwd` and `Send_Signal` are no-ops off Unix for the `lsof`/`kill`
//!   steps.
//! - `Shutdown_All` ignores per-terminal dispose errors.
//! - Never returns `Err`.

use std::sync::Arc;

use serde_json::{Value, json};

use crate::RunTime::ApplicationRunTime::ApplicationRunTime;

/// The terminal id named by argument 0.
fn Id_From_Args(Arguments:&[Value]) -> u64 {

	Arguments.first().and_then(Value::as_u64).unwrap_or(0)
}

/// The live working directory of `PID` via `lsof`, falling back to `Fallback`
/// when `lsof` cannot answer.
fn Cwd_Of(PID:u32, Fallback:&str) -> String {

	#[cfg(unix)]
	{
		let Output = std::process::Command::new("lsof")
			.args(["-a", "-p", &PID.to_string(), "-d", "cwd", "-Fn"])
			.output();

		if let Ok(Output) = Output {
			let Text = String::from_utf8_lossy(&Output.stdout);

			for Line in Text.lines() {
				if let Some(Path) = Line.strip_prefix('n') {
					if !Path.is_empty() {
						return Path.to_string();
					}
				}
			}
		}
	}

	let _ = PID;

	Fallback.to_string()
}

/// `localPty:getCwd(id)`: the terminal process's current directory.
pub fn Get_Cwd(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:&[Value],
) -> Result<Value, String> {

	match RunTime
		.Environment
		.ApplicationState
		.Feature
		.Terminals
		.Get(Id_From_Args(Arguments))

	{
		Some(State) => {
			let Fallback = State.GetWorkingDirectory();

			match State.OSProcessIdentifier {
				Some(PID) => Ok(json!(Cwd_Of(PID, &Fallback))),

				None => Ok(json!(Fallback)),
			}
		},

		None => {
			Store::Discard::Ack(Store::Discard::Reason::New("Terminal:PTYMisc"))
		},
	}
}

/// `localPty:getInitialCwd(id)`: the terminal state's recorded working
/// directory, which `setCwd` can update.
pub fn Get_Initial_Cwd(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:&[Value],
) -> Result<Value, String> {

	match RunTime
		.Environment
		.ApplicationState
		.Feature
		.Terminals
		.Get(Id_From_Args(Arguments))

	{
		Some(State) => Ok(json!(State.GetWorkingDirectory())),

		None => {
			Store::Discard::Ack(Store::Discard::Reason::New("Terminal:PTYMisc"))
		},
	}
}

/// `localPty:clearBuffer(id)`: drop the recent-output replay buffer for `id`.
pub fn Clear_Buffer(Arguments:&[Value]) -> Result<Value, String> {

	let ID = Id_From_Args(Arguments);

	if ID > 0 {
		crate::Environment::TerminalProvider::RemoveTerminalOutputBuffer(ID);
	}

	Store::Discard::Ack(Store::Discard::Reason::New("Terminal:PTYMisc"))
}

/// `localPty:sendSignal(id, signal)`: send `signal` (a name like `SIGINT` or a
/// number) to the terminal's process.
pub fn Send_Signal(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:&[Value],
) -> Result<Value, String> {

	let ID = Id_From_Args(Arguments);

	let Signal = match Arguments.get(1) {
		Some(Value::String(Text)) => Text.clone(),

		Some(Value::Number(Number)) => {
			Number.as_u64().map(|Each| Each.to_string()).unwrap_or_default()
		},

		_ => String::new(),
	};

	if ID == 0 || Signal.is_empty() {
		return Store::Discard::Ack(Store::Discard::Reason::New(
			"Terminal:PTYMisc",
		));
	}

	let PID = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Terminals
		.Get(ID)
		.and_then(|State| State.OSProcessIdentifier);

	if let Some(PID) = PID {
		#[cfg(unix)]
		{
			let _ = std::process::Command::new("kill")
				.args(["-s", &Signal, &PID.to_string()])
				.status();
		}

		let _ = PID;
	}

	Store::Discard::Ack(Store::Discard::Reason::New("Terminal:PTYMisc"))
}

/// `localPty:shutdownAll`: dispose every active terminal.
pub async fn Shutdown_All(
	RunTime:Arc<ApplicationRunTime>,
) -> Result<Value, String> {

	use Common::Terminal::Provider::Trait as _;

	let IDs:Vec<u64> = RunTime
		.Environment
		.ApplicationState
		.Feature
		.Terminals
		.GetAll()
		.into_values()
		.map(|State| State.Identifier)
		.collect();

	for ID in IDs {
		let _ = RunTime.Environment.DisposeTerminal(ID).await;
	}

	Store::Discard::Ack(Store::Discard::Reason::New("Terminal:PTYMisc"))
}

/// `localPty:{setParentWindow,setNextCommandId,setUnicodeVersion,
/// requestDetachInstance,acceptDetachInstanceReply,getWslPath}`: no detached
/// pty host and no Windows WSL, so these acknowledge with `null`.
pub fn Acknowledge() -> Result<Value, String> {

	Store::Discard::Ack(Store::Discard::Reason::New("Terminal:PTYMisc"))
}
