//! # LibraryMountain::ProcessManagement::CocoonManagement::CocoonProcessState: Cocoon process lifecycle state
//!
//! ## Contract
//!
//! - `CocoonProcessState` holds `ChildProcess`, `IsRunning`, `StartTime`,
//!   `RestartCount`, `LastRestartTime` and `RestartTx`.
//! - `Default` constructs the idle state: no child, not running, zero restart
//!   count, no timestamps and no restart sender.
//!
//! ## Limits
//!
//! - In-memory state only; it does not synchronize access or reap processes.

use tokio::process::Child;

/// Mutable lifecycle state for the Cocoon child process.
pub(crate) struct CocoonProcessState {

	/// Handle to the spawned Cocoon child process, when one is owned.
	pub(crate) ChildProcess:Option<Child>,

	/// Whether the Cocoon child is considered running.
	pub(crate) IsRunning:bool,

	/// Instant when the current Cocoon child was spawned.
	pub(crate) StartTime:Option<tokio::time::Instant>,

	/// Number of restart attempts scheduled since launch.
	pub(crate) RestartCount:u32,

	/// Instant of the last scheduled restart, when recorded.
	pub(crate) LastRestartTime:Option<tokio::time::Instant>,

	/// Channel used by the health monitor to schedule an automatic restart.
	/// Each send carries the backoff duration in seconds.
	pub(crate) RestartTx:Option<tokio::sync::mpsc::Sender<u64>>,
}

impl Default for CocoonProcessState {

	/// Creates the idle state with no child, no restart count and no timers.
	fn default() -> Self {
		Self {
			ChildProcess:None,

			IsRunning:false,

			LastRestartTime:None,

			RestartCount:0,

			RestartTx:None,

			StartTime:None,
		}
	}
}
