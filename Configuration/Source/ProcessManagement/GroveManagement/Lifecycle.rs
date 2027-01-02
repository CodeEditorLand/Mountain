//! # LibraryMountain::ProcessManagement::GroveManagement::Lifecycle: Grove lifecycle operations
//!
//! ## Contract
//!
//! - Declares `InitializeGrove` (GroveStart entry) and `HardKillGrove` (shared stop + session release).
//!
//! ## Limits
//!
//! - Declaration-only category router; restart suppression/allow controls delegate directly to Hosted::Platform::Process::Supervisor::Runtime::Control::Restart.

/// InitializeGrove: starts the Grove sidecar.
pub mod InitializeGrove;

/// HardKillGrove: force-terminates the supervised child.
pub mod HardKillGrove;
