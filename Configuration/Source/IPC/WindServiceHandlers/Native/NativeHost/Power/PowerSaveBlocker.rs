//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Power::PowerSaveBlocker: power-save blocker atoms
//!
//! ## Contract
//!
//! - `Start() -> Result<Value, String>`: on macOS spawns `caffeinate -dimsu`,
//!   stores the child under a fresh blocker id in `Blockers` and returns the
//!   id; elsewhere returns `null`.
//! - `Stop(Arguments) -> Result<Value, String>`: kills and reaps the blocker
//!   named by argument 0, returning `true` when found and `false` otherwise.
//! - `Is_Started() -> Result<Value, String>`: prunes exited children and
//!   returns whether any blocker is still running.
//! - `On_Battery() -> Result<Value, String>`: on macOS returns whether `pmset
//!   -g batt` output contains `Battery Power`; elsewhere `false`.
//! - `MUST` answer `Ok` always; a poisoned `Blockers` mutex is recovered
//!   (mechanism: `Err(Poisoned) => Poisoned.into_inner()`).
//! - Refuses `Start` when `caffeinate` cannot spawn; `Err` carries the error
//!   text (mechanism: `Result` and `map_err`).
//!
//! ## Limits
//!
//! - `Start` answers `null` and never creates a blocker off macOS.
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
