//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Test::ConcurrentWritesKeepEveryTerminal: ConcurrentWritesKeepEveryTerminal

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TerminalState::default();

		let mut Tasks = Vec::new();

		for Index in 1..=32u64 {
			let Writer = State.clone();

			Tasks.push(tokio::spawn(async move {
				let Terminal = TerminalStateDTO::Create(
					Index,

					format!("terminal-{Index}"),

					&json!({}),

					"/bin/sh".to_string(),
				)
				.expect("terminal DTO");

				Writer.AddOrUpdate(Index, Terminal).await;
			}));
		}

		for Task in Tasks {
			Task.await.expect("writer task");
		}

		assert_eq!(State.Count(), 32);

		assert_eq!(State.GetAll().len(), 32);

		for Index in 1..=32u64 {
			assert!(State.Contains(Index));

			assert_eq!(
				State.Get(Index).map(|Terminal| Terminal.Name),

				Some(format!("terminal-{Index}"))
			);
		}

		// Concurrent identifier allocations are unique and cover 1..=32.
		let Fresh = TerminalState::default();

		let mut Tasks = Vec::new();

		for _ in 0..32 {
			let Allocator = Fresh.clone();

			Tasks.push(tokio::spawn(async move {
				Allocator.GetNextTerminalIdentifier().await
			}));
		}

		let mut Identifiers = Vec::new();

		for Task in Tasks {
			Identifiers.push(Task.await.expect("allocator task"));
		}

		Identifiers.sort_unstable();

		assert_eq!(Identifiers, (1..=32).collect::<Vec<u64>>());
	});
}

use serde_json::json;

use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState,
};
