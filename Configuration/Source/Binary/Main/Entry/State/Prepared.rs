//! # LibraryMountain::Binary::Main::Entry::State::Prepared: prepared boot values
//!
//! ## Contract
//!
//! - Struct: the boot values prepared before Tauri builder construction.
//!
//! ## Limits
//!
//! - Carries data only; no behaviour.

use std::sync::Arc;

use Echo::Scheduler::Struct as Scheduler;

use crate::ApplicationState::State::ApplicationState::SharedApplicationState::Type as SharedApplicationState;

/// The boot values prepared before Tauri builder construction.
pub struct Struct {
	/// Shared application state managed by Tauri.
	pub AppStateArc:SharedApplicationState,

	/// Echo scheduler handle used by setup and graceful shutdown.
	pub Scheduler:Arc<Scheduler>,

	/// Selected localhost port for the embedded server.
	pub ServerPort:u16,

	/// Localhost URL built from `ServerPort`.
	pub LocalhostURL:String,

	/// The resolved build-organization route record.
	pub Route:crate::Route::Record::Struct,
}

