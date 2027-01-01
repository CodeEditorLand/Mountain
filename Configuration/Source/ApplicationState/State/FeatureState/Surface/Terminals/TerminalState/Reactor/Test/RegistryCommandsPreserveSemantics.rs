//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::Test::RegistryCommandsPreserveSemantics: RegistryCommandsPreserveSemantics

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = TerminalState::default();

		let First = TerminalStateDTO::Create(
			1,

			"pwsh".to_string(),

			&json!({ "cwd": "/work" }),

			"/bin/pwsh".to_string(),
		)
		.expect("first terminal DTO");

		let Second = TerminalStateDTO::Create(
			2,

			"bash".to_string(),

			&json!({ "shellArgs": ["-l"] }),

			"/bin/bash".to_string(),
		)
		.expect("second terminal DTO");

		// First async write lazily starts the actor; the snapshot reads below
		// observe the published registry.
		State.AddOrUpdate(1, First).await;

		State.AddOrUpdate(2, Second).await;

		assert_eq!(State.Count(), 2);

		assert!(State.Contains(1));

		assert!(State.Contains(2));

		assert!(!State.Contains(3));

		assert_eq!(
			State.Get(1).map(|Terminal| Terminal.Name),

			Some("pwsh".to_string())
		);

		assert_eq!(
			State.ReadTerminal(1, |Terminal| Terminal.Name.clone()),

			Some("pwsh".to_string())
		);

		assert!(
			State.ReadTerminal(3, |Terminal| Terminal.Name.clone()).is_none()
		);

		assert_eq!(
			State.Get(2).map(|Terminal| Terminal.ShellArguments),

			Some(vec!["-l".to_string()])
		);

		assert_eq!(
			State.Get(1).and_then(|Terminal| Terminal.CurrentWorkingDirectory),

			Some(std::path::PathBuf::from("/work"))
		);

		// Absent-key behavior stays `None`.
		assert!(State.Get(3).is_none());

		assert!(State.GetArc(3).is_none());

		// `GetArc` returns an immutable shared snapshot under the feature.
		assert_eq!(
			State.GetArc(1).map(|Terminal| Terminal.Identifier),

			Some(1)
		);

		let All = State.GetAll();

		assert_eq!(All.len(), 2);

		assert_eq!(
			All.get(&1).map(|Terminal| Terminal.Name.clone()),

			Some("pwsh".to_string())
		);

		assert_eq!(
			All.get(&2).map(|Terminal| Terminal.Name.clone()),

			Some("bash".to_string())
		);

		assert_eq!(State.Identifiers(), vec![1, 2]);

		assert_eq!(
			State.ActiveIdentities(),

			vec![(1, "pwsh".to_string(), 0), (2, "bash".to_string(), 0)]
		);

		// Replacing an existing id swaps the stored DTO in the next snapshot.
		let Replacement = TerminalStateDTO::Create(
			1,

			"pwsh-renamed".to_string(),

			&json!({}),

			"/bin/pwsh".to_string(),
		)
		.expect("replacement DTO");

		State.AddOrUpdate(1, Replacement).await;

		assert_eq!(State.Count(), 2);

		assert_eq!(
			State.Get(1).map(|Terminal| Terminal.Name),

			Some("pwsh-renamed".to_string())
		);

		// Removing reports the removed shared handle and is idempotent.
		let Removed = State.Remove(1).await;

		assert_eq!(
			Removed.map(|Terminal| Terminal.Name.clone()),

			Some("pwsh-renamed".to_string())
		);

		assert!(State.Remove(1).await.is_none());

		assert!(!State.Contains(1));

		assert!(State.Get(1).is_none());

		assert!(State.GetArc(1).is_none());

		assert_eq!(State.Count(), 1);

		assert_eq!(State.Identifiers(), vec![2]);

		// Clearing drops every active terminal but keeps the registry usable.
		let Third = TerminalStateDTO::Create(
			3,

			"zsh".to_string(),

			&json!({}),

			"/bin/zsh".to_string(),
		)
		.expect("third terminal DTO");

		State.AddOrUpdate(3, Third).await;

		assert_eq!(State.Count(), 2);

		State.Clear().await;

		assert_eq!(State.Count(), 0);

		assert!(State.GetAll().is_empty());

		assert!(!State.Contains(2));

		assert!(!State.Contains(3));

		assert!(State.Identifiers().is_empty());

		assert!(State.ActiveIdentities().is_empty());

		// Identifier allocation starts at 1 and is not reset by Clear.
		assert_eq!(State.GetNextTerminalIdentifier().await, 1);

		assert_eq!(State.GetNextTerminalIdentifier().await, 2);

		State.Clear().await;

		assert_eq!(State.GetNextTerminalIdentifier().await, 3);

		// Absent-key update commands are refused without publishing changes.
		assert!(!State.UpdateTitle(99, "ghost".to_string()).await);

		assert!(!State.UpdateShellType(99, "bash".to_string()).await);

		assert!(!State.UpdateCWD(99, std::path::PathBuf::from("/tmp")).await);

		assert!(State.Start(99).await.is_none());

		assert!(State.AppendOutput(99, b"x").await.is_none());

		assert_eq!(State.Count(), 0);
	});
}

use serde_json::json;

use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::TerminalState::TerminalsTerminalState as TerminalState,
};
