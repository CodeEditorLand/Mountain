//! # LibraryMountain::IPC::ReactorConformance::State::Keybindings: keybinding-registry reactor checks
//!
//! ## Contract
//!
//! - With `ReactorKeybindings`, exercises keybinding insertion, sourced
//!   replacement, lookup precedence, revision bumps, command removal and source
//!   removal through the real `KeybindingState` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Keybindings` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorKeybindings")]
	{
		use crate::{
			ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::KeybindingsKeybindingStateRow as KeybindingState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Keybindings";

		let AddKeybinding = "Keybindings::AddKeybinding";

		let RemoveKeybinding = "Keybindings::RemoveKeybinding";

		Suite::new(
			"State::Keybindings",

			Family,

			vec![
				Verify(
					"appends-and-bumps-revision",

					AddKeybinding,

					Family,

					|| {
						let State = KeybindingState::default();

						assert_eq!(State.GetRevision(), 0);

						assert_eq!(State.LookupKeybinding("cmd.a"), None);

						assert!(State.GetAllKeybindings().is_empty());

						Run(async {
							State
								.AddKeybinding(
									"cmd.a".to_string(),

									"ctrl+a".to_string(),

									None,
								)
								.await;

							assert_eq!(State.GetRevision(), 1);

							assert_eq!(
								State.LookupKeybinding("cmd.a"),

								Some("ctrl+a".to_string())
							);

							State
								.AddKeybinding(
									"cmd.b".to_string(),

									"ctrl+b".to_string(),

									Some("editorFocus".to_string()),
								)
								.await;

							assert_eq!(State.GetRevision(), 2);

							let Entries = State.GetAllKeybindings();

							assert_eq!(Entries.len(), 2);

							assert_eq!(Entries[0].CommandID, "cmd.a");

							assert_eq!(Entries[0].Source, None);

							assert_eq!(Entries[1].CommandID, "cmd.b");

							assert_eq!(
								Entries[1].When.as_deref(),

								Some("editorFocus")
							);
						});
					},
				),

				Verify(
					"sourced-replacement-keeps-lookup-precedence",

					"Keybindings::AddKeybindingFromSource",

					Family,

					|| {
						let State = KeybindingState::default();

						Run(async {
							State
								.AddKeybinding(
									"cmd.a".to_string(),

									"ctrl+a".to_string(),

									None,
								)
								.await;

							State
								.AddKeybindingFromSource(
									"cmd.a".to_string(),

									"ctrl+shift+a".to_string(),

									None,

									"ext.one".to_string(),
								)
								.await;

							assert_eq!(State.GetRevision(), 2);

							assert_eq!(State.GetAllKeybindings().len(), 2);

							// The earlier user entry still wins lookup.
							assert_eq!(
								State.LookupKeybinding("cmd.a"),

								Some("ctrl+a".to_string())
							);

							let Entries = State.GetAllKeybindings();

							assert_eq!(
								Entries[1].Source.as_deref(),

								Some("ext.one")
							);

							// Replacing the same command+source removes only
							// that source's previous entry and appends the
							// replacement at the end.
							State
								.AddKeybindingFromSource(
									"cmd.a".to_string(),

									"ctrl+shift+b".to_string(),

									None,

									"ext.one".to_string(),
								)
								.await;

							assert_eq!(State.GetRevision(), 3);

							let Entries = State.GetAllKeybindings();

							assert_eq!(Entries.len(), 2);

							assert_eq!(Entries[0].Source, None);

							assert_eq!(
								Entries[1].Source.as_deref(),

								Some("ext.one")
							);

							assert_eq!(Entries[1].Keybinding, "ctrl+shift+b");
						});
					},
				),

				Verify(
					"removes-every-entry-for-command",

					RemoveKeybinding,

					Family,

					|| {
						let State = KeybindingState::default();

						Run(async {
							State
								.AddKeybinding(
									"cmd.user".to_string(),

									"ctrl+u".to_string(),

									None,
								)
								.await;

							State
								.AddKeybindingFromSource(
									"cmd.ext".to_string(),

									"ctrl+e".to_string(),

									None,

									"ext.one".to_string(),
								)
								.await;

							State
								.AddKeybindingFromSource(
									"cmd.ext".to_string(),

									"ctrl+alt+e".to_string(),

									Some("editorFocus".to_string()),

									"ext.two".to_string(),
								)
								.await;

							State
								.AddKeybindingFromSource(
									"cmd.only".to_string(),

									"ctrl+o".to_string(),

									None,

									"ext.one".to_string(),
								)
								.await;

							assert_eq!(State.GetRevision(), 4);

							State.RemoveKeybinding("cmd.missing").await;

							assert_eq!(State.GetRevision(), 4);

							assert_eq!(State.GetAllKeybindings().len(), 4);

							State.RemoveKeybinding("cmd.ext").await;

							assert_eq!(State.GetRevision(), 5);

							assert_eq!(State.LookupKeybinding("cmd.ext"), None);

							let Entries = State.GetAllKeybindings();

							assert_eq!(Entries.len(), 2);

							assert_eq!(Entries[0].CommandID, "cmd.user");

							assert_eq!(Entries[1].CommandID, "cmd.only");

							State.RemoveKeybinding("cmd.ext").await;

							assert_eq!(State.GetRevision(), 5);
						});
					},
				),

				Verify(
					"removes-only-entries-from-source",

					"Keybindings::RemoveKeybindingsBySource",

					Family,

					|| {
						let State = KeybindingState::default();

						Run(async {
							State
								.AddKeybinding(
									"cmd.user".to_string(),

									"ctrl+u".to_string(),

									None,
								)
								.await;

							State
								.AddKeybindingFromSource(
									"cmd.a".to_string(),

									"ctrl+a".to_string(),

									None,

									"ext.one".to_string(),
								)
								.await;

							State
								.AddKeybindingFromSource(
									"cmd.b".to_string(),

									"ctrl+b".to_string(),

									None,

									"ext.one".to_string(),
								)
								.await;

							State
								.AddKeybindingFromSource(
									"cmd.c".to_string(),

									"ctrl+c".to_string(),

									None,

									"ext.two".to_string(),
								)
								.await;

							assert_eq!(State.GetRevision(), 4);

							assert_eq!(
								State
									.RemoveKeybindingsBySource("ext.one")
									.await,

								2
							);

							assert_eq!(State.GetRevision(), 5);

							let Entries = State.GetAllKeybindings();

							assert_eq!(Entries.len(), 2);

							assert_eq!(Entries[0].CommandID, "cmd.user");

							assert_eq!(Entries[0].Source, None);

							assert_eq!(Entries[1].CommandID, "cmd.c");

							assert_eq!(
								State
									.RemoveKeybindingsBySource("ext.one")
									.await,

								0
							);

							assert_eq!(
								State
									.RemoveKeybindingsBySource("missing")
									.await,

								0
							);

							assert_eq!(State.GetRevision(), 5);
						});
					},
				),

				Verify(
					"first-matching-entry-wins",

					"Keybindings::LookupKeybinding",

					Family,

					|| {
						let State = KeybindingState::default();

						Run(async {
							State
								.AddKeybinding(
									"cmd.a".to_string(),

									"ctrl+a".to_string(),

									None,
								)
								.await;

							State
								.AddKeybindingFromSource(
									"cmd.a".to_string(),

									"ctrl+alt+a".to_string(),

									Some("editorFocus".to_string()),

									"ext.one".to_string(),
								)
								.await;

							assert_eq!(
								State.LookupKeybinding("cmd.a"),

								Some("ctrl+a".to_string())
							);

							assert_eq!(
								State.LookupKeybinding("cmd.missing"),

								None
							);
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorKeybindings"))]
	{
		Unsupported("State::Keybindings", "Keybindings", "ReactorKeybindings")
	}
}
