//! # LibraryMountain::IPC::Cancellation::BindCurrent: bind handler stop verb
//!
//! ## Contract
//!
//! - `Fn(Target::Enum)`: publish the internal id a handler just minted, so a
//!   `Cancel` envelope naming this request's correlation id can reach the
//!   family's own stop verb. A no-op when the call did not arrive through a
//!   correlated invoke (gRPC paths, the WebSocket tier, direct router tests) -
//!   there is no envelope that could name it.
//!
//! ## Limits
//!
//! - Reads the task-local set by `Scoped::Fn`; outside it this returns without
//!   work.

/// Publish the internal id a handler just minted, so a `Cancel` envelope
/// naming this request's correlation id can reach the family's own stop verb.
///
/// A no-op when the call did not arrive through a correlated invoke (gRPC
/// paths, the WebSocket tier, direct router tests) - there is no envelope that
/// could name it.
pub fn Fn(Target:Target::Enum) {
	let Ok((ID, Registry)) = CurrentRequest::Const
		.try_with(|(ID, Registry)| (ID.clone(), Registry.clone()))
	else {
		return;
	};

	// Clone the slot out first so the registry read is never held while the
	// per-request lock is taken.
	let Slot = Registry.read(&ID, |_, Entry| Entry.Bound.clone());

	match M!(Let_Some(Slot, Slot, {
		return;
	}))
	.lock()
	{
		Ok(mut Guard) => {
			*Guard = Target;
		},

		Err(_) => {},
	}
}

use super::State::{
	CurrentRequest,
	Target,
};
