//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle::StopProcessSupervisor: stop process supervisor

use crate::Hosted::Platform::Process::Supervisor;

/// Stops the Grove process supervisor.
pub async fn Fn() { Supervisor::Runtime::Control::Stop::Fn("grove").await; }
