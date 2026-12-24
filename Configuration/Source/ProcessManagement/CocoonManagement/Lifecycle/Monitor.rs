//! # LibraryMountain::ProcessManagement::CocoonManagement::Lifecycle::Monitor: reload scheduling and child polling
//!
//! Router for reload scheduling and child polling; each child owns one
//! operation.

/// Queues a reload respawn after a timeout hard-kill.
#[path = "ScheduleReloadRestart.rs"]
pub mod ScheduleReloadRestart;

/// Checks the stored child once without waiting for the monitor tick.
#[path = "PollCocoonExit.rs"]
pub mod PollCocoonExit;
