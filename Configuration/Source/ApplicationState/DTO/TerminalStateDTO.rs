//! # LibraryMountain::ApplicationState::DTO::TerminalStateDTO: terminal state and handles
//!
//! ## Contract
//!
//! - `Create(<Identifier>, <Name>, <OptionsValue>, <DefaultShellPath>) ->
//!   Result<TerminalStateDTO, String>`: parses `shellPath`, `shellArgs` and
//!   `cwd` from the options JSON with validation.
//! - `IsRunning() -> bool`, `HasInputChannel() -> bool`, `GetWorkingDirectory()
//!   -> String`, `ClearHandles()`: report and clear runtime state.
//! - `PtyMasterHandle`: `Arc<Mutex<Box<dyn MasterPty + Send>>>` kept alive for
//!   resize and drop-to-kill semantics.
//! - `MUST` skip runtime handles in serde and print them as opaque placeholders
//!   in the manual `Debug` impl.
//! - Refuses a name over 128 bytes, a shell path over 1,024 bytes, more than
//!   100 arguments, and an argument over 4,096 bytes (mechanism: `Result` with
//!   `String`).
//!
//! ## Limits
//!
//! - `Create` does not parse the `env` object; `EnvironmentVariables` starts as
//!   `None`.
//! - `MaxEnvironmentVariables` is declared but not enforced.
//!
//! Cohesive mechanism: `PtyMasterHandle` aliases the master handle type stored
//! by `TerminalStateDTO`.

use std::{collections::HashMap, path::PathBuf, sync::Arc};

use parking_lot::Mutex;

use portable_pty::MasterPty;

use serde::{Deserialize, Serialize};

use serde_json::Value;

use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};

/// Thread-safe handle around a portable-pty master PTY. We keep the handle
/// alive past CreateTerminal so Resize / drop-to-kill semantics work. Not
/// Clone / Serialize; the surrounding struct marks it `#[serde(skip)]`.
pub type PtyMasterHandle = Arc<parking_lot::Mutex<Box<dyn MasterPty + Send>>>;

/// Maximum terminal name length
const MaxTerminalNameLength:usize = 128;

/// Maximum shell path length
const MaxShellPathLength:usize = 1024;

/// Maximum number of shell arguments
const MaxShellArguments:usize = 100;

/// Maximum argument string length
const MaxArgumentLength:usize = 4096;

/// Maximum number of environment variables
const MaxEnvironmentVariables:usize = 1000;

/// Holds the complete state and runtime resources for a single pseudo-terminal
/// (PTY) instance. This includes configuration, process identifiers, and
/// handles for I/O tasks.
/// `Debug` is implemented manually at the bottom of this file because the
/// `PTYMaster` field stores `dyn MasterPty + Send`, which does not itself
/// implement `Debug`. The manual impl prints the master handle as an opaque
/// placeholder so the surrounding struct remains `Debug`-printable.
#[derive(Clone, Serialize, Deserialize)]
pub struct TerminalStateDTO {

	// --- Identifiers ---
	/// Unique terminal identifier
	pub Identifier:u64,

	/// Terminal display name
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Name:String,

	/// OS process identifier (if running)
	pub OSProcessIdentifier:Option<u32>,

	// --- Configuration ---
	/// Shell executable path
	#[serde(skip_serializing_if = "String::is_empty")]
	pub ShellPath:String,

	/// Shell launch arguments
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub ShellArguments:Vec<String>,

	/// Current working directory
	pub CurrentWorkingDirectory:Option<PathBuf>,

	/// Environment variables map
	#[serde(skip_serializing_if = "Option::is_none")]
	pub EnvironmentVariables:Option<HashMap<String, Option<String>>>,

	/// Whether this is a PTY terminal
	pub IsPTY:bool,

	/// Dynamic title set by `localPty:updateProperty` (property 2 = Title,
	/// 3 = OverrideName). Starts as empty; non-empty values override
	/// the `Name` shown in the workbench tab.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Title:String,

	/// Shell type identifier forwarded by the workbench via
	/// `localPty:updateProperty` (property 5 = ShellType). Free-form
	/// string label e.g. `"bash"`, `"zsh"`, `"fish"`, `"pwsh"`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ShellType:Option<String>,

	// --- Runtime Handles ---
	/// Channel for sending input to PTY
	#[serde(skip)]
	pub PTYInputTransmitter:Option<TokioMPSC::Sender<String>>,

	/// Handle for output reader task
	#[serde(skip)]
	pub ReaderTaskHandle:Option<Arc<TokioMutex<Option<JoinHandle<()>>>>>,

	/// Handle for process wait task
	#[serde(skip)]
	pub ProcessWaitHandle:Option<Arc<TokioMutex<Option<JoinHandle<()>>>>>,

	/// Master PTY handle kept alive for `Resize` and for ownership semantics
	/// (dropping the master closes the slave, terminating the shell).
	#[serde(skip)]
	pub PTYMaster:Option<PtyMasterHandle>,
}

impl TerminalStateDTO {

	/// Creates a new `TerminalStateDTO` by parsing terminal options from a
	/// `serde_json::Value` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Name` exceeds 128 bytes, the shell path exceeds
	/// 1,024 bytes, more than 100 arguments are supplied, or an argument
	/// exceeds 4,096 bytes.
	pub fn Create(
		Identifier:u64,

		Name:String,

		OptionsValue:&Value,

		DefaultShellPath:String,
	) -> Result<Self, String> {
		// Validate name length
		if Name.len() > MaxTerminalNameLength {
			return Err(format!(
				"Terminal name exceeds maximum length of {} bytes",

				MaxTerminalNameLength
			));
		}

		let ShellPath = M!(OptionsValue
			|> Key("shellPath")
			|> Texted
			|> Or(DefaultShellPath.as_str()))
		.to_string();

		// Validate shell path length
		if ShellPath.len() > MaxShellPathLength {
			return Err(format!(
				"Shell path exceeds maximum length of {} bytes",

				MaxShellPathLength
			));
		}

		let ShellArguments = match M!(OptionsValue |> Key("shellArgs")) {
			Some(Value::Array(Array)) => {
				let Args:Vec<String> = Array
					.iter()
					.filter_map(Value::as_str)
					.map(String::from)
					.collect();

				// Validate argument count
				if Args.len() > MaxShellArguments {
					return Err(format!(
						"Shell arguments exceed maximum count of {}",

						MaxShellArguments
					));
				}

				// Validate individual argument lengths
				for Argument in &Args {
					if Argument.len() > MaxArgumentLength {
						return Err(format!(
							"Shell argument exceeds maximum length of {} bytes",

							MaxArgumentLength
						));
					}
				}

				Args
			},

			_ => Vec::new(),
		};

		// A more complete implementation would parse the `env` object.
		Ok(Self {
			CurrentWorkingDirectory:M!(OptionsValue
			|> Key("cwd")
			|> Texted
			|> Map(PathBuf::from)),
			EnvironmentVariables:None,
			Identifier,
			IsPTY:true,
			Name,
			OSProcessIdentifier:None,
			PTYInputTransmitter:None,
			PTYMaster:None,
			ProcessWaitHandle:None,
			ReaderTaskHandle:None,
			ShellArguments,
			ShellPath,
			ShellType:None,
			Title:String::new(),
		})
	}

	/// Checks if the terminal process is currently running.
	pub fn IsRunning(&self) -> bool { self.OSProcessIdentifier.is_some() }

	/// Checks if the terminal has an active PTY input channel.
	pub fn HasInputChannel(&self) -> bool { self.PTYInputTransmitter.is_some() }

	/// Returns the working directory as a string, or an empty string if unset.
	pub fn GetWorkingDirectory(&self) -> String {
		self.CurrentWorkingDirectory
			.as_ref()
			.and_then(|Path| Path.to_str())
			.unwrap_or("")
			.to_string()
	}

	/// Clears the runtime handles (useful when terminating terminal).
	pub fn ClearHandles(&mut self) {
		self.PTYInputTransmitter = None;

		self.ReaderTaskHandle = None;

		self.ProcessWaitHandle = None;

		self.PTYMaster = None;
	}
}

impl std::fmt::Debug for TerminalStateDTO {

	fn fmt(&self, Formatter:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("TerminalStateDTO")
			.field("Identifier", &self.Identifier)
			.field("Name", &self.Name)
			.field("OSProcessIdentifier", &self.OSProcessIdentifier)
			.field("ShellPath", &self.ShellPath)
			.field("ShellArguments", &self.ShellArguments)
			.field("CurrentWorkingDirectory", &self.CurrentWorkingDirectory)
			.field("EnvironmentVariables", &self.EnvironmentVariables)
			.field("IsPTY", &self.IsPTY)
			.field("Title", &self.Title)
			.field("ShellType", &self.ShellType)
			.field(
				"PTYInputTransmitter",

				&self.PTYInputTransmitter.as_ref().map(|_| "<channel>"),
			)
			.field(
				"ReaderTaskHandle",

				&self.ReaderTaskHandle.as_ref().map(|_| "<task>"),
			)
			.field(
				"ProcessWaitHandle",

				&self.ProcessWaitHandle.as_ref().map(|_| "<task>"),
			)
			.field(
				"PTYMaster",

				&self.PTYMaster.as_ref().map(|_| "<master-pty>"),
			)
			.finish()
	}
}
