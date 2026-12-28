//! # LibraryMountain::IPC::ReactorDomainCommands::Runtime::Handle: process-wide lazy proactor handle
//!
//! ## Contract
//!
//! - `Fn()` MUST initialize the `DomainProactor` on the current Tokio runtime
//!   on first call and return the same handle afterwards.
//!
//! ## Limits
//!
//! - Panics if called outside a Tokio runtime on first initialization; every
//!   production call comes from `Runtime::Dispatch::Fn` inside the runtime.
//! - The handle is tied to the Tokio runtime that was current on first
//!   initialization. Production runs one long-lived runtime, so the proactor
//!   task lives for the process; tests must drive every dispatch from one
//!   shared runtime (see `Test::Support::Run`) or completions queued after that
//!   runtime is dropped are lost.

static HANDLE:OnceLock<ProactorHandle<Completion::Struct>> = OnceLock::new();

/// Returns the process-wide bounded domain proactor handle, spawning it once.
pub fn Fn() -> &'static ProactorHandle<Completion::Struct> {

	HANDLE.get_or_init(|| {
		let (Handle, _Task) = spawn_proactor(
			DomainProactor::Struct,

			Capacity::Const,

			|_Event:Event::Enum| {},
		);

		Handle
	})
}

use std::sync::OnceLock;

use Reactor::Actor::{ProactorHandle, spawn_proactor};

use super::{
	super::DomainProactor::{self, Completion, Event},
	Capacity,
};
