//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO: terminal state and handles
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
//! by `Struct`.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use parking_lot::Mutex;
use portable_pty::MasterPty;
use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::Mutex as TokioMutex;
use tokio::sync::mpsc as TokioMPSC;
use tokio::task::JoinHandle;

/// Holds the complete state and runtime resources for a single pseudo-terminal
/// (PTY) instance. This includes configuration, process identifiers, and
/// handles for I/O tasks.
/// `Debug` is implemented manually in `ImplDebug` because the
/// `PTYMaster` field stores `dyn MasterPty + Send`, which does not itself
/// implement `Debug`. The manual impl prints the master handle as an opaque
/// placeholder so the surrounding struct remains `Debug`-printable.
#[derive(Clone, Serialize, Deserialize)]
pub struct Struct {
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
	pub PTYMaster:Option<PtyMasterHandle::Type>,
}

pub mod PtyMasterHandle;
mod Support;
pub mod Create;
pub mod IsRunning;
pub mod HasInputChannel;
pub mod GetWorkingDirectory;
pub mod ClearHandles;
pub mod ImplDebug;
