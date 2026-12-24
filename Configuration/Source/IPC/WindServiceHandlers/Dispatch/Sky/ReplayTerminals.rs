//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::ReplayTerminals: emit active terminals
//!

use serde_json::Value;

use crate::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Struct as TerminalState;

/// Emit `sky://terminal/create` for every active terminal.
///
/// Same ordering as [`super::ReplaySCMGroups::Fn`]: the map is read under the
/// guard, the guard is released, and only then is the event emitted.
pub(super) fn Fn<F>(Terminals:&TerminalState, Emit:F) -> usize
where
	F: Fn(&str, Value) -> bool, {
	let mut Count:usize = 0;

	let mut Payloads:Vec<Value> = Vec::new();

	Terminals.with_active(|Map| {
		let _ = Map.scan::<u64, ()>(.., |TerminalID, Arc| {
			let (Name, PID) = {
				let State = Arc.lock();

				(State.Name.clone(), State.OSProcessIdentifier.unwrap_or(0))
			};

			Payloads.push(serde_json::json!({
				"id": *TerminalID,
				"name": Name,
				"pid": PID,
			}));

			std::ops::ControlFlow::Continue(())
		});
	});

	for Payload in Payloads {
		if Emit("sky://terminal/create", Payload) {
			Count += 1;
		}
	}

	Count
}
