//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Test::AppendOutputBoundsAndStartReplay: AppendOutputBoundsAndStartReplay

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TerminalState::default();

		let mut Terminal = TerminalStateDTO::Create(
			8,

			"pwsh".to_string(),

			&json!({}),

			"/bin/pwsh".to_string(),
		)
		.expect("terminal DTO");

		Terminal.OSProcessIdentifier = Some(99);

		State.AddOrUpdate(8, Terminal).await;

		// Before `Start`, output chunks are buffered and report `false`.
		assert_eq!(State.AppendOutput(8, b"early ").await, Some(false));

		assert_eq!(State.AppendOutput(8, b"output").await, Some(false));

		// `ReactorTerminal`: the replay shard owns pending output, so the
		// registry's mirror start only flips the started bit.
		#[cfg(not(feature = "ReactorTerminal"))]
		assert_eq!(
			State
				.Get(8)
				.map(|Terminal| Terminal.PendingOutput.clone()),

			Some(b"early output".to_vec())
		);

		assert!(
			!State
				.Get(8)
				.map(|Terminal| Terminal.PTYStarted)
				.unwrap_or(true)
		);

		// `Start` consumes the pending bytes as the replay exactly once.
		let Outcome = State.Start(8).await.expect("start outcome");

		assert_eq!(Outcome.Name, "pwsh");

		assert_eq!(Outcome.PID, 99);

		#[cfg(not(feature = "ReactorTerminal"))]
		assert_eq!(Outcome.Replay, b"early output".to_vec());

		#[cfg(feature = "ReactorTerminal")]
		assert!(Outcome.Replay.is_empty());

		assert!(
			State
				.Get(8)
				.map(|Terminal| Terminal.PTYStarted)
				.unwrap_or(false)
		);

		#[cfg(not(feature = "ReactorTerminal"))]
		assert_eq!(
			State
				.Get(8)
				.map(|Terminal| Terminal.PendingOutput.clone()),

			Some(Vec::new())
		);


		assert!(State.Start(8).await.expect("second start outcome").Replay.is_empty());

		// After `Start`, chunks report `true` (emit live) and are not buffered.
		assert_eq!(State.AppendOutput(8, b"live").await, Some(true));

		#[cfg(not(feature = "ReactorTerminal"))]
		assert_eq!(
			State
				.Get(8)
				.map(|Terminal| Terminal.PendingOutput.clone()),

			Some(Vec::new())
		);

		// Pre-start pending output is bounded to `MaxBufferedBytes`, keeping
		// the newest suffix.
		let MaxBufferedBytes = crate::Environment::Runtime::TerminalProvider::Output::MaxBufferedBytes::Const;

		let mut Bounded = TerminalStateDTO::Create(
			9,

			"bounded".to_string(),

			&json!({}),

			"/bin/sh".to_string(),
		)
		.expect("bounded terminal DTO");

		Bounded.PTYStarted = false;

		State.AddOrUpdate(9, Bounded).await;

		assert_eq!(
			State.AppendOutput(9, &vec![b'x'; MaxBufferedBytes]).await,

			Some(false)
		);

		assert_eq!(State.AppendOutput(9, b"tail").await, Some(false));

		let Pending = State
			.Get(9)
			.map(|Terminal| Terminal.PendingOutput)
			.unwrap_or_default();

		assert_eq!(Pending.len(), MaxBufferedBytes);

		assert!(Pending.ends_with(b"tail"));

		// The oldest bytes were dropped; the retained buffer is the suffix.
		assert_eq!(Pending[0], b'x');

		let Outcome = State.Start(9).await.expect("bounded start outcome");

		#[cfg(not(feature = "ReactorTerminal"))]
		assert_eq!(Outcome.Replay, Pending);

		#[cfg(feature = "ReactorTerminal")]
		assert!(Outcome.Replay.is_empty());
	});
}

use serde_json::json;

use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState,
};
