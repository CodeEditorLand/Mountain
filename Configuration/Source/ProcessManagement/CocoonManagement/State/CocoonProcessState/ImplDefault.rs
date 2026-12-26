//! # LibraryMountain::ProcessManagement::CocoonManagement::State::CocoonProcessState::ImplDefault: idle state
//!
//! ## Contract
//!
//! - `Default for Struct`: constructs the idle state: no child, not running,
//!   zero restart count, no timestamps, no restart sender and no suppression/
//!   force/in-progress flags.
//!
//! ## Limits
//!
//! - In-memory state only; it does not synchronize access or reap processes.

impl Default for Struct {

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

use super::Struct;
