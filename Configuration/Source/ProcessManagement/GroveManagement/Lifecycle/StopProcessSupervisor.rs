//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::StopProcessSupervisor: stops the Grove process supervisor

use crate::Hosted::Platform::Process::Supervisor;

/// Stops the Grove process supervisor.
pub async fn Fn() { Supervisor::Runtime::Control::Stop::Fn("grove").await; }
