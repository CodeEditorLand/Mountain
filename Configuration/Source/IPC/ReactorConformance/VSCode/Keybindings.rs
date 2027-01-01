//! # LibraryMountain::IPC::ReactorConformance::VSCode::Keybindings: VS Code keybinding-registry oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::Keybindings`.
//! - With `ReactorKeybindings`, exercises the real `KeybindingState` registry
//!   against expectations copied from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/platform/keybinding/
//!   common/keybindingsRegistry.ts` and
//!   `vs/platform/keybinding/test/common/keybindingResolver.test.ts` (cited per
//!   check).
//! - Without `ReactorKeybindings`, the suite holds one `Unsupported` check
//!   naming the missing feature.
//!
//! ## Limits
//!
//! - VS Code resolves keybindings against a context (`when` clauses, weights,
//!   chords and user removal entries). Mountain's registry stores raw entries
//!   and looks a command up by its first matching entry, so context evaluation,
//!   `when`-clause specificity and chord dispatch live outside this suite.
//! - `keybindingResolver.test.ts:579-583` returns a command's keybindings with
//!   the later-defined keybinding first, while Mountain's `LookupKeybinding`
//!   returns the first inserted entry. The multi-keybinding check therefore
//!   asserts that both keybindings are retained and that lookup resolves the
//!   command, not which of the two keybindings lookup returns.
//! - VS Code's `setExtensionKeybindings` replaces an extension's whole
//!   keybinding list (`keybindingsRegistry.ts:188-208`); Mountain replaces the
//!   previous entry for the same command and source. The re-registration check
//!   only re-registers the same command from the same source, where both agree.
//! - Each check uses a fresh `KeybindingState::default()`.

use Reactor::Conformance::{Check, Suite};

/// Builds the `VSCode::Keybindings` behavioural suite.
pub fn Fn() -> Suite {

	let Family = "VSCode::Keybindings";

	#[cfg(feature = "ReactorKeybindings")]
	{
		use crate::{
			ApplicationState::State::FeatureState::Editor::Keybindings::KeybindingState::KeybindingsKeybindingStateRow as KeybindingState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Registry = "VSCode::Keybindings::Registry";

		let mut Checks:Vec<Check> = Vec::new();

		// Oracle: keybindingsRegistry.ts:161-186 (registerKeybindingRule
		// registers a default keybinding for the rule id) and
		// keybindingResolver.test.ts:46-63 (`resolve key`: a keybinding
		// resolves to its command when it matches and to no command when it
		// does not).
		Checks.push(Verify(
			"registered-rule-resolves-command",

			Registry,

			Family,

			|| {
				let State = KeybindingState::default();

				assert_eq!(
					State.LookupKeybinding("workbench.action.files.save"),

					None
				);

				assert!(State.GetAllKeybindings().is_empty());

				Run(async {
					State
						.AddKeybinding(
							"workbench.action.files.save".to_string(),

							"ctrl+s".to_string(),

							None,
						)
						.await;

					assert_eq!(
						State.LookupKeybinding("workbench.action.files.save"),

						Some("ctrl+s".to_string())
					);

					assert_eq!(
						State.LookupKeybinding("workbench.action.files.saveAs"),

						None
					);

					let Entries = State.GetAllKeybindings();

					assert_eq!(Entries.len(), 1);

					assert_eq!(
						Entries[0].CommandID,

						"workbench.action.files.save"
					);

					assert_eq!(Entries[0].Keybinding, "ctrl+s");

					assert_eq!(Entries[0].When, None);

					assert_eq!(Entries[0].Source, None);
				});
			},
		));

		// Oracle: keybindingResolver.test.ts:440-461, 579-583 (resolve command
		// 2: the command `second` is bound to two keybindings, KeyX and KeyZ,
		// and lookupKeybindings('second') returns both; either key resolves
		// the command).
		Checks.push(Verify(
			"multiple-keybindings-for-one-command-are-retained",

			Registry,

			Family,

			|| {
				let State = KeybindingState::default();

				Run(async {
					State
						.AddKeybinding(
							"second".to_string(),

							"ctrl+x".to_string(),

							None,
						)
						.await;

					State
						.AddKeybindingFromSource(
							"second".to_string(),

							"ctrl+z".to_string(),

							None,

							"ext.one".to_string(),
						)
						.await;

					let Entries = State.GetAllKeybindings();

					assert_eq!(Entries.len(), 2);

					assert!(
						Entries.iter().all(|Entry| Entry.CommandID == "second")
					);

					let Keys:Vec<String> = Entries
						.iter()
						.map(|Entry| Entry.Keybinding.clone())
						.collect();

					assert!(Keys.contains(&"ctrl+x".to_string()));

					assert!(Keys.contains(&"ctrl+z".to_string()));

					assert!(State.LookupKeybinding("second").is_some());

					assert_eq!(State.LookupKeybinding("other"), None);
				});
			},
		));

		// Oracle: keybindingResolver.test.ts:183-195 (`removal with unspecified
		// when and unspecified keybinding`: removing `yes1` removes its entry
		// regardless of its when clause and leaves `yes2` in place) and
		// :141-153 (`removal with matching keybinding and when` leaves `yes2`).
		Checks.push(Verify(
			"unconditional-removal-removes-command-regardless-of-when",

			Registry,

			Family,

			|| {
				let State = KeybindingState::default();

				Run(async {
					State
						.AddKeybinding(
							"yes1".to_string(),

							"ctrl+a".to_string(),

							Some("1 == a".to_string()),
						)
						.await;

					State
						.AddKeybinding(
							"yes2".to_string(),

							"ctrl+b".to_string(),

							Some("2 == b".to_string()),
						)
						.await;

					assert_eq!(
						State.LookupKeybinding("yes1"),

						Some("ctrl+a".to_string())
					);

					State.RemoveKeybinding("yes1").await;

					assert_eq!(State.LookupKeybinding("yes1"), None);

					assert_eq!(
						State.LookupKeybinding("yes2"),

						Some("ctrl+b".to_string())
					);

					assert_eq!(State.GetAllKeybindings().len(), 1);

					assert_eq!(State.GetAllKeybindings()[0].CommandID, "yes2");
				});
			},
		));

		// Oracle: keybindingsRegistry.ts:161-186, 225-244 (each registered rule
		// returns a disposable that removes exactly that rule) and
		// keybindingResolver.test.ts:81-109 (`simple 1`, `simple 2`: unrelated
		// defaults and overrides are preserved).
		Checks.push(Verify(
			"sourced-removal-removes-only-that-source",

			Registry,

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

					assert_eq!(
						State.RemoveKeybindingsBySource("ext.one").await,

						2
					);

					assert_eq!(State.LookupKeybinding("cmd.a"), None);

					assert_eq!(State.LookupKeybinding("cmd.b"), None);

					assert_eq!(
						State.LookupKeybinding("cmd.user"),

						Some("ctrl+u".to_string())
					);

					assert_eq!(
						State.LookupKeybinding("cmd.c"),

						Some("ctrl+c".to_string())
					);

					let Entries = State.GetAllKeybindings();

					assert_eq!(Entries.len(), 2);

					assert!(Entries.iter().all(|Entry| {
						Entry.Source.as_deref() != Some("ext.one")
					}));
				});
			},
		));

		// Oracle: keybindingResolver.test.ts:111-139 (a removal whose when or
		// keybinding does not match a default leaves both defaults intact) and
		// keybindingsRegistry.ts:161-186 (disposing a rule that is not
		// registered does not disturb registered rules).
		Checks.push(Verify(
			"removing-absent-entries-is-a-noop",

			Registry,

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

					assert_eq!(
						State.RemoveKeybindingsBySource("missing").await,

						0
					);

					State.RemoveKeybinding("cmd.missing").await;

					assert_eq!(
						State.LookupKeybinding("cmd.user"),

						Some("ctrl+u".to_string())
					);

					assert_eq!(State.GetAllKeybindings().len(), 1);

					assert_eq!(
						State.GetAllKeybindings()[0].CommandID,

						"cmd.user"
					);
				});
			},
		));

		// Oracle: keybindingsRegistry.ts:188-208 (`setExtensionKeybindings`
		// replaces an extension's keybindings with the newly supplied rules, so
		// re-registering a rule for the same command from the same extension
		// leaves one extension entry carrying the new keybinding).
		Checks.push(Verify(
			"same-source-re-registration-replaces-previous",

			Registry,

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

					State
						.AddKeybindingFromSource(
							"cmd.a".to_string(),

							"ctrl+shift+b".to_string(),

							None,

							"ext.one".to_string(),
						)
						.await;

					let Entries = State.GetAllKeybindings();

					assert_eq!(Entries.len(), 2);

					assert_eq!(Entries[0].Source, None);

					assert_eq!(Entries[0].Keybinding, "ctrl+a");

					assert_eq!(Entries[1].Source.as_deref(), Some("ext.one"));

					assert_eq!(Entries[1].Keybinding, "ctrl+shift+b");

					assert_eq!(
						Entries
							.iter()
							.filter(|Entry| {
								Entry.Source.as_deref() == Some("ext.one")
							})
							.count(),

						1
					);
				});
			},
		));

		Suite::new("VSCode::Keybindings", Family, Checks)
	}

	#[cfg(not(feature = "ReactorKeybindings"))]
	{
		Suite::new(
			"VSCode::Keybindings",

			Family,

			vec![Check::Unsupported(
				"VSCode::Keybindings::Registry/feature-off",

				"VSCode::Keybindings::Registry",

				Family,

				"ReactorKeybindings not compiled: no keybinding-state reactor is available to exercise",
			)],
		)
	}
}
