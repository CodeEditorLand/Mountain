//! # LibraryMountain::ProcessManagement::CocoonManagement::CocoonProcessState: Cocoon process lifecycle state
//!
//! ## Contract
//!
//! - `CocoonProcessState` holds `ChildProcess`, `IsRunning`, `StartTime`,
//!   `RestartCount`, `LastRestartTime`, `RestartTx`, `RestartSuppressed`,
//!   `ForceRestart` and `RestartInProgress`.
//! - `Default` constructs the idle state: no child, not running, zero restart
//!   count, no timestamps, no restart sender and no suppression/force/
//!   in-progress flags.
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

	/// Set by a deliberate shutdown/close so the health monitor records the
	/// exit but does not schedule a respawn. Cleared by the next successful
	/// explicit launch or a close rollback, not by an in-flight respawn.
	pub(crate) RestartSuppressed:bool,

	/// One-shot reload request: the next observed exit schedules a restart even
	/// when the crash-loop budget is exhausted, then clears this flag.
	pub(crate) ForceRestart:bool,

	/// Set while a restart worker is launching a replacement child so another
	/// stale backoff cannot start a second Cocoon on the same port.
	pub(crate) RestartInProgress:bool,
}

impl Default for CocoonProcessState {
	/// Creates the idle state with no child, no restart count and no timers.
	fn default() -> Self {
		Self {
			ChildProcess:None,

			ForceRestart:false,

			IsRunning:false,

			LastRestartTime:None,

			RestartCount:0,

			RestartInProgress:false,

			RestartSuppressed:false,

			RestartTx:None,

			StartTime:None,
		}
	}
}
