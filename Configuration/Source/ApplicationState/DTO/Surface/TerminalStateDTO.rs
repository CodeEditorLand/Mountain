//! # LibraryMountain::ApplicationState::DTO::Surface::TerminalStateDTO: terminal state and handles
//!
//! ## Contract
//!
//! - `Create(<Identifier>, <Name>, <OptionsValue>, <DefaultShellPath>) ->
//!   Result<TerminalStateDTO, String>`: parses `shellPath`, `shellArgs`, `cwd`
//!   and `env` from the options JSON with validation.
//! - `IsRunning() -> bool`, `HasInputChannel() -> bool`, `GetWorkingDirectory()
//!   -> String`, `ClearHandles()`: report and clear runtime state.
//! - `PTYMasterHandle`: `Arc<Mutex<Box<dyn MasterPty + Send>>>` kept alive for
//!   resize and drop-to-kill semantics.
//! - `MUST` skip runtime handles in serde and print them as opaque placeholders
//!   in the manual `Debug` impl.
//! - Refuses a name over 128 bytes, a shell path over 1,024 bytes, more than
//!   100 arguments, and an argument over 4,096 bytes (mechanism: `Result` with
//!   `String`).
//!
//! ## Limits
//!
//! - `MaxEnvironmentVariables` is declared but not enforced.
//!
//! Cohesive mechanism: `PTYMasterHandle` aliases the master handle type stored
//! by `SurfaceTerminalStateDTO`.

/// Holds the complete state and runtime resources for a single pseudo-terminal
/// (PTY) instance. This includes configuration, process identifiers, and
/// handles for I/O tasks.
/// `Debug` is implemented manually in `ImplDebug` because the
/// `PTYMaster` field stores `dyn MasterPty + Send`, which does not itself
/// implement `Debug`. The manual impl prints the master handle as an opaque
/// placeholder so the surrounding struct remains `Debug`-printable.
#[derive(Clone, Serialize, Deserialize)]
pub struct SurfaceTerminalStateDTO {
	// --- Identifiers ---
	/// Unique terminal identifier
	pub Identifier: u64,

	/// Terminal display name
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Name: String,

	/// OS process identifier (if running)
	pub OSProcessIdentifier: Option<u32>,

	// --- Configuration ---
	/// Shell executable path
	#[serde(skip_serializing_if = "String::is_empty")]
	pub ShellPath: String,

	/// Shell launch arguments
	#[serde(skip_serializing_if = "Vec::is_empty")]
	pub ShellArguments: Vec<String>,

	/// Current working directory
	pub CurrentWorkingDirectory: Option<PathBuf>,

	/// Environment variables map
	#[serde(skip_serializing_if = "Option::is_none")]
	pub EnvironmentVariables: Option<BBTreeMap<String, Option<String>>>,

	/// Whether this is a PTY terminal
	pub IsPTY: bool,

	/// Dynamic title set by `localPty:updateProperty` (property 2 = Title,
	/// 3 = OverrideName). Starts as empty; non-empty values override
	/// the `Name` shown in the workbench tab.
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Title: String,

	/// Shell type identifier forwarded by the workbench via
	/// `localPty:updateProperty` (property 5 = ShellType). Free-form
	/// string label e.g. `"bash"`, `"zsh"`, `"fish"`, `"pwsh"`.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ShellType: Option<String>,

	// --- Runtime Handles ---
	/// Channel for sending input to PTY
	#[serde(skip)]
	pub PTYInputTransmitter: Option<TokioMPSC::Sender<String>>,

	/// Handle for output reader task
	#[serde(skip)]
	pub ReaderTaskHandle: Option<Arc<TokioMutex<Option<JoinHandle<()>>>>>,

	/// Handle for process wait task
	#[serde(skip)]
	pub ProcessWaitHandle: Option<Arc<TokioMutex<Option<JoinHandle<()>>>>>,

	/// Master PTY handle kept alive for `Resize` and for ownership semantics
	/// (dropping the master closes the slave, terminating the shell).
	#[serde(skip)]
	pub PTYMaster: Option<PTYMasterHandle::TerminalStateDTOPTYMasterHandle>,

	/// Duplicated killer handle for the spawned shell. Kept in state so
	/// `DisposeTerminal` can terminate the child while the wait task owns the
	/// original `Child`.
	#[serde(skip)]
	pub ProcessKiller:
		Option<ProcessKillerHandle::TerminalStateDTOProcessKillerHandle>,

	/// Whether the workbench has announced `localPty:start` for this terminal.
	/// While false, PTY output is buffered but not emitted to Sky, because the
	/// workbench has not yet inserted the `LocalPTY` into its `_ptys` map and
	/// would drop the first chunks (notably PowerShell's `ESC[6n` cursor
	/// query, without which PSReadLine never draws a prompt).
	#[serde(skip)]
	pub PTYStarted: bool,

	/// Output chunks produced before `PTYStarted` became true, held here
	/// (bounded by `MaxBufferedBytes`) so `localPty:start` can take and replay
	/// them atomically without depending on the shared replay-buffer map.
	#[serde(skip)]
	pub PendingOutput: Vec<u8>,

	/// Last terminal dimensions reported by `localPty:createProcess` or
	/// `localPty:resize`. Replay entries and revived PTYs use these instead of
	/// an arbitrary default so restored output wraps exactly as it did live.
	#[serde(default = "DefaultColumns")]
	pub Columns: u16,

	/// Last terminal row count (see `Columns`).
	#[serde(default = "DefaultRows")]
	pub Rows: u16,

	/// Per-terminal shell-integration nonce injected into `VSCODE_NONCE`.
	#[serde(skip)]
	pub ShellIntegrationNonce: String,

	/// Serialized normal-buffer output captured before an application restart,
	/// prepended to live reattach replays for this revived terminal.
	#[serde(skip)]
	pub ReplaySeed: Option<Vec<u8>>,

	/// Original terminal id when this terminal was revived from persisted
	/// state; layout expansion resolves old layout ids through it.
	#[serde(default)]
	pub RestoredFromID: u64,
}

/// Default terminal width when a launch carries no dimensions.
pub(crate) fn DefaultColumns() -> u16 { 80 }

/// Default terminal height when a launch carries no dimensions.
pub(crate) fn DefaultRows() -> u16 { 24 }

pub mod PTYMasterHandle;

pub mod ProcessKillerHandle;

mod Support;

pub mod Create;

pub mod IsRunning;

pub mod HasInputChannel;

pub mod GetWorkingDirectory;

pub mod ClearHandles;

pub mod ImplDebug;

use std::{path::PathBuf, sync::Arc};

use bbtree::unsync::BBTreeMap;
use parking_lot::Mutex;
use portable_pty::MasterPty;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::{
	sync::{Mutex as TokioMutex, mpsc as TokioMPSC},
	task::JoinHandle,
};
