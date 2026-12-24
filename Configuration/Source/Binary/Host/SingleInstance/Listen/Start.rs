//! # LibraryMountain::Binary::Host::SingleInstance::Listen::Start: spawn the accept thread
//!
//! ## Contract
//!
//! - `Fn() -> bool`: takes the stored listener and token and spawns the named
//!   `MountainSingleInstance` thread running `AcceptLoop::Fn`; returns `true`
//!   only when the thread was spawned, `false` when no listener or token was
//!   published or the spawn failed.
//!
//! ## Limits
//!
//! - A listener that was not stored is never recreated.

use super::AcceptLoop;
use super::ListenerSlot;
use super::Token;
use crate::dev_log;

/// Spawns the accept thread. Returns `false` when no listener was published or
/// the thread could not be spawned.
pub fn Fn() -> bool {
	let Some(ListenerValue) = ListenerSlot::Fn().lock().take() else {
		return false;
	};

	let Some(TokenValue) = Token::Static.get().cloned() else {
		return false;
	};

	match std::thread::Builder::new()
		.name("MountainSingleInstance".to_string())
		.spawn(move || AcceptLoop::Fn(ListenerValue, TokenValue))
	{
		Ok(_) => {
			dev_log!(
				"lifecycle",
				"[SingleInstance] Primary accept loop started"
			);

			true
		},

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"warn: [SingleInstance] Failed to start accept thread: {}",
				Error
			);

			false
		},
	}
}
