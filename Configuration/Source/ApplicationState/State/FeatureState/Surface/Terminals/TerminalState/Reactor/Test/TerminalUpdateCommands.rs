//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Test::TerminalUpdateCommands: TerminalUpdateCommands

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TerminalState::default();

		let mut Terminal = TerminalStateDTO::Create(
			7,

			"pwsh".to_string(),

			&json!({}),

			"/bin/pwsh".to_string(),
		)
		.expect("terminal DTO");

		Terminal.OSProcessIdentifier = Some(4242);

		State.AddOrUpdate(7, Terminal).await;

		assert!(State.UpdateTitle(7, "build".to_string()).await);

		assert_eq!(
			State.Get(7).map(|Terminal| Terminal.Title),

			Some("build".to_string())
		);

		assert!(State.UpdateShellType(7, "pwsh".to_string()).await);

		assert_eq!(
			State.Get(7).and_then(|Terminal| Terminal.ShellType),

			Some("pwsh".to_string())
		);

		assert!(
			State.UpdateCWD(7, std::path::PathBuf::from("/tmp/work")).await
		);

		assert_eq!(
			State.Get(7).and_then(|Terminal| Terminal.CurrentWorkingDirectory),

			Some(std::path::PathBuf::from("/tmp/work"))
		);

		// Updating a title to an empty string is still an explicit write.
		assert!(State.UpdateTitle(7, String::new()).await);

		assert_eq!(
			State.Get(7).map(|Terminal| Terminal.Title),

			Some(String::new())
		);

		// `Start` returns the identity and marks the terminal started.
		let Outcome = State.Start(7).await.expect("start outcome");

		assert_eq!(Outcome.Name, "pwsh");

		assert_eq!(Outcome.PID, 4242);

		assert!(Outcome.Replay.is_empty());

		assert!(
			State.Get(7).map(|Terminal| Terminal.PTYStarted).unwrap_or(false)
		);

		// A second start reports the identity again but never replays twice.
		let Again = State.Start(7).await.expect("second start outcome");

		assert_eq!(Again.Name, "pwsh");

		assert_eq!(Again.PID, 4242);

		assert!(Again.Replay.is_empty());
	});
}

use serde_json::json;

use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState,
};
