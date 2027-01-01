//! # LibraryMountain::IPC::WindServiceHandlers::Dispatch::Sky::Test::ReplayTerminalsSurvivesAListenerThatReentersTheGuard: a replay of active terminals survives a listener that re-enters the guard

/// The same shape for `ActiveTerminals`: `sky://terminal/create` reaches
/// the terminal provider, which reads the terminal map.
#[tokio::test]
async fn Fn() {

	let Terminals = TerminalState::default();

	let DTO = TerminalStateDTO::Create(
		1,

		"zsh".to_string(),

		&json!({}),

		"/bin/zsh".to_string(),
	)
	.expect("terminal DTO");

	#[cfg(not(feature = "ReactorTerminalState"))]
	Terminals.AddOrUpdate(1, DTO);

	#[cfg(feature = "ReactorTerminalState")]
	Terminals.AddOrUpdate(1, DTO).await;

	let (Sender, Receiver) = tokio::sync::oneshot::channel();

	std::thread::spawn(move || {
		let ListenerTerminals = Terminals.clone();

		let _ = Sender.send(ReplayTerminals(&Terminals, |_Event, _Payload| {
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

use serde_json::json;

use super::{super::ReplayTerminals::Fn as ReplayTerminals, Support::Bound};

use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState,
};
