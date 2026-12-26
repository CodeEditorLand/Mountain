//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker: power-save blocker atoms
//!
//! ## Contract
//!
//! - `Start() -> Result<Value, String>`: on macOS spawns `caffeinate -dimsu`,
//!   on Windows starts a thread that holds
//!   `SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED |
//!   ES_DISPLAY_REQUIRED)` until stopped; stores the blocker under a fresh id
//!   in `Blockers` and returns the id; elsewhere returns `null`.
//! - `Stop(Arguments) -> Result<Value, String>`: stops the blocker named by
//!   argument 0 (kills and reaps the `caffeinate` child, or signals and joins
//!   the Windows execution-state thread), returning `true` when found and
//!   `false` otherwise.
//! - `Is_Started() -> Result<Value, String>`: prunes exited children / finished
//!   threads and returns whether any blocker is still running.
//! - `On_Battery() -> Result<Value, String>`: on macOS returns whether `pmset
//!   -g batt` output contains `Battery Power`; on Windows whether
//!   `GetSystemPowerStatus` reports AC offline with a battery present;
//!   elsewhere `false`.
//! - `MUST` answer `Ok` always; a poisoned `Blockers` mutex is recovered
//!   (mechanism: `Err(Poisoned) => Poisoned.into_inner()`).
//! - Refuses `Start` when `caffeinate` cannot spawn; `Err` carries the error
//!   text (mechanism: `Result` and `map_err`).
//!
//! ## Limits
//!
//! - `Start` answers `null` and never creates a blocker on hosts other than
//!   macOS and Windows.
//! - On Windows the execution state is held by a dedicated thread; stopping the
//!   blocker signals that thread to clear `ES_CONTINUOUS` and joins it.
//! - `On_Battery` treats a failed `pmset` command as not on battery.
//! - Does not kill children when the process exits.
//!
//! Cohesive mechanism: `Start`, `Stop` and `Is_Started` share the `Blockers`
//! child table and `NextBlocker` counter; splitting them would break their
//! common id space.

pub mod Blockers;

pub mod NextBlocker;

pub mod Table;

pub mod Prune;

pub mod Start;

pub mod Stop;

pub mod Is_Started;

pub mod On_Battery;

/// One live power-save blocker owned by `Blockers`.
pub(super) enum Blocker {
	/// macOS: the `caffeinate` child process.
	#[cfg(target_os = "macos")]
	Child(std::process::Child),

	/// Windows: the thread holding the execution state until signalled.
	#[cfg(target_os = "windows")]
	Thread {
		/// Signals the thread to clear the execution state and exit.
		Stop:std::sync::mpsc::Sender<()>,

		/// The thread running `SetThreadExecutionState`.
		Thread:std::thread::JoinHandle<()>,
	},

	/// Other hosts have no blocker backend; never constructed.
	#[cfg(not(any(target_os = "macos", target_os = "windows")))]
	Unsupported,
}
