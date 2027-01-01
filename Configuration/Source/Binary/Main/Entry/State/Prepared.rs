//! # LibraryMountain::Binary::Main::Entry::State::Prepared: prepared boot values
//!
//! ## Contract
//!
//! - Struct: the boot values prepared before Tauri builder construction.
//!
//! ## Limits
//!
//! - Carries data only; no behaviour.

/// The boot values prepared before Tauri builder construction.
pub struct StatePrepared {
	/// Shared application state managed by Tauri.
	pub AppStateArc: SharedApplicationState,

	/// Echo scheduler handle used by setup and graceful shutdown.
	pub Scheduler: Arc<Scheduler>,

	/// Selected localhost port for the embedded server.
	pub ServerPort: u16,

	/// Localhost URL built from `ServerPort`.
	pub LocalhostURL: String,

	/// The resolved build-organization route record.
	pub Route: crate::Route::Record::RouteRecordRow,
}

use std::sync::Arc;

use Echo::Scheduler::EchoScheduler as Scheduler;

use crate::ApplicationState::State::ApplicationState::SharedApplicationState::ApplicationStateSharedApplicationState as SharedApplicationState;
