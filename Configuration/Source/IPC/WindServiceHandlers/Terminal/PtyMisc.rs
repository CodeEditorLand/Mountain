//! # Mountain::IPC::WindServiceHandlers::Terminal::PtyMisc
//!
//! ## What this is
//!
//! The remaining `localPty` atoms the workbench calls: `getCwd` (the process's
//! live working directory from `lsof`, falling back to the recorded one),
//! `getInitialCwd` (the directory the terminal was created in), `clearBuffer`
//! (drop the replay buffer for one id), `sendSignal` (`kill -s <Signal>` on
//! the terminal's process) and `shutdownAll` (dispose every active terminal).
//!
//! ## Why it exists
//!
//! These calls fell through as unknown commands, so the terminal's cwd
//! indicator stayed empty, "send signal" did nothing and shutdown left
//! terminals running.
//!
//! ## What it refuses
//!
//! - An unknown terminal id: `null`, never a guessed process.
//! - An empty or missing signal: nothing is sent.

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
	let ID = Id_From_Args(Arguments);

	match RunTime.Environment.ApplicationState.Feature.Terminals.Get(ID) {
		Some(State) => {
			let Fallback = State.GetWorkingDirectory();

			match State.OSProcessIdentifier {
				Some(PID) => Ok(json!(Cwd_Of(PID, &Fallback))),

				None => Ok(json!(Fallback)),
			}
		},

		None => Ok(Value::Null),
	}
}

/// `localPty:getInitialCwd(id)`: the directory the terminal was created in.
pub fn Get_Initial_Cwd(
	RunTime:Arc<ApplicationRunTime>,

	Arguments:&[Value],
) -> Result<Value, String> {
	let ID = Id_From_Args(Arguments);

	match RunTime.Environment.ApplicationState.Feature.Terminals.Get(ID) {
		Some(State) => Ok(json!(State.GetWorkingDirectory())),

		None => Ok(Value::Null),
	}
}

/// `localPty:clearBuffer(id)`: drop the recent-output replay buffer for `id`.
pub fn Clear_Buffer(Arguments:&[Value]) -> Result<Value, String> {
	let ID = Id_From_Args(Arguments);

	if ID > 0 {
		crate::Environment::TerminalProvider::RemoveTerminalOutputBuffer(ID);
	}

	Ok(Value::Null)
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
		return Ok(Value::Null);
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

	Ok(Value::Null)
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

	Ok(Value::Null)
}

/// `localPty:{setParentWindow,setNextCommandId,setUnicodeVersion,
/// requestDetachInstance,acceptDetachInstanceReply,getWslPath}`: no detached
/// pty host and no Windows WSL, so these acknowledge with `null`.
pub fn Acknowledge() -> Result<Value, String> { Ok(Value::Null) }
