//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::Test::ReplayTerminalsSurvivesAListenerThatReentersTheGuard: a replay of active terminals survives a listener that re-enters the guard

use serde_json::json;

use super::super::ReplayTerminals::Fn as ReplayTerminals;
use super::Support::Bound;
use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::TerminalState::Struct as TerminalState,
};

/// The same shape for `ActiveTerminals`: `sky://terminal/create` reaches
/// the terminal provider, which reads the terminal map.
#[tokio::test]
async fn Fn() {
	let Terminals = TerminalState::default();

	Terminals.AddOrUpdate(
		1,
		TerminalStateDTO::Create(
			1,
			"zsh".to_string(),
			&json!({}),
			"/bin/zsh".to_string(),
		)
		.expect("terminal DTO"),
	);

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	std::thread::spawn(move || {
		let ListenerTerminals = Terminals.clone();

		let _ =
			Sender.send(ReplayTerminals(&Terminals, |_Event, _Payload| {
				let _ = ListenerTerminals.Contains(1);

				true
			}));
	});

	assert_eq!(
		tokio::time::timeout(Bound::Const, Receiver)
			.await
			.expect("replay held ActiveTerminals across emit")
			.expect("replay thread panicked"),
		1
	);
}
