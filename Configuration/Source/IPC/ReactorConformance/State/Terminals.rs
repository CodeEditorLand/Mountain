//! # LibraryMountain::IPC::ReactorConformance::State::Terminals: terminal-registry reactor checks
//!
//! ## Contract
//!
//! - With `ReactorTerminalState`, exercises terminal registration, reads,
//!   removal, clearing, identifier allocation, update commands, auto-reply
//!   rules and revived-id mappings through the real `TerminalState` handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.
//! - PTY output appends, start replay and actual process spawning are not
//!   exercised because they require a live terminal provider.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `Terminals` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorTerminalState")]
	{
		use std::path::PathBuf;

		use serde_json::json;

		use crate::{
			ApplicationState::{
				DTO::Surface::TerminalStateDTO::Struct as TerminalStateDTO,
				State::FeatureState::Surface::Terminals::{
					AutoReplyRule::Struct as AutoReplyRule,
					TerminalState::Struct as TerminalState,
				},
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "Terminals";

		let AddOrUpdate = "Terminals::AddOrUpdate";

		let Remove = "Terminals::Remove";

		let Clear = "Terminals::Clear";

		let NextIdentifier = "Terminals::GetNextTerminalIdentifier";

		let UpdateTitle = "Terminals::UpdateTitle";

		let UpdateShellType = "Terminals::UpdateShellType";

		let UpdateCwd = "Terminals::UpdateCwd";

		let InstallAutoReply = "Terminals::InstallAutoReply";

		let Revived = "Terminals::InsertRevivedID";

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

		let Rule = |Match:&str, Answer:&str, Custom:bool| {
			AutoReplyRule {
				Match:Match.to_string(),

				Answer:Answer.to_string(),

				UseCustomAnswer:Custom,
			}
		};

		Suite::new(
			"State::Terminals",

			Family,

			vec![
				Verify("add-replace-and-reads", AddOrUpdate, Family, || {
					let State = TerminalState::default();

					Run(async {
						State.AddOrUpdate(1, First.clone()).await;

						State.AddOrUpdate(2, Second.clone()).await;

						assert_eq!(State.Count(), 2);

						assert!(State.Contains(1));

						assert!(State.Contains(2));

						assert!(!State.Contains(3));

						assert_eq!(
							State.Get(1).map(|Terminal| Terminal.Name),

							Some("pwsh".to_string())
						);

						assert_eq!(
							State.ReadTerminal(1, |Terminal| {
								Terminal.Name.clone()
							}),

							Some("pwsh".to_string())
						);

						assert!(
							State
								.ReadTerminal(3, |Terminal| {
									Terminal.Name.clone()
								})
								.is_none()
						);

						assert_eq!(
							State
								.Get(2)
								.map(|Terminal| Terminal.ShellArguments),

							Some(vec!["-l".to_string()])
						);

						assert_eq!(
							State.Get(1).and_then(|Terminal| {
								Terminal.CurrentWorkingDirectory
							}),

							Some(PathBuf::from("/work"))
						);

						assert!(State.Get(3).is_none());

						assert!(State.GetArc(3).is_none());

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

						// Replacing an existing identifier swaps the stored
						// DTO.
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
					});
				}),

				Verify("remove-drops-only-target", Remove, Family, || {
					let State = TerminalState::default();

					Run(async {
						State.AddOrUpdate(1, First.clone()).await;

						State.AddOrUpdate(2, Second.clone()).await;

						assert!(State.Remove(2).await.is_some());

						assert_eq!(State.Count(), 1);

						assert!(State.Contains(1));

						assert!(!State.Contains(2));

						assert!(State.Remove(3).await.is_none());

						assert_eq!(State.Count(), 1);
					});
				}),

				Verify(
					"clear-empties-registry-keeps-counter",

					Clear,

					Family,

					|| {
						let State = TerminalState::default();

						Run(async {
							assert_eq!(
								State.GetNextTerminalIdentifier().await,

								1
							);

							assert_eq!(
								State.GetNextTerminalIdentifier().await,

								2
							);

							State.AddOrUpdate(1, First.clone()).await;

							State.AddOrUpdate(2, Second.clone()).await;

							State.Clear().await;

							assert_eq!(State.Count(), 0);

							assert!(State.GetAll().is_empty());

							assert_eq!(
								State.GetNextTerminalIdentifier().await,

								3
							);
						});
					},
				),

				Verify(
					"identifier-starts-at-one-and-increments",

					NextIdentifier,

					Family,

					|| {
						let State = TerminalState::default();

						Run(async {
							assert_eq!(
								State.GetNextTerminalIdentifier().await,

								1
							);

							assert_eq!(
								State.GetNextTerminalIdentifier().await,

								2
							);

							assert_eq!(
								State.GetNextTerminalIdentifier().await,

								3
							);
						});
					},
				),

				Verify(
					"update-title-existing-only",

					UpdateTitle,

					Family,

					|| {
						let State = TerminalState::default();

						Run(async {
							State.AddOrUpdate(1, First.clone()).await;

							assert!(
								State
									.UpdateTitle(1, "renamed".to_string())
									.await
							);

							assert_eq!(
								State.Get(1).map(|Terminal| Terminal.Title),

								Some("renamed".to_string())
							);

							assert!(
								!State
									.UpdateTitle(99, "ghost".to_string())
									.await
							);

							assert_eq!(State.Count(), 1);
						});
					},
				),

				Verify(
					"update-shell-type-existing-only",

					UpdateShellType,

					Family,

					|| {
						let State = TerminalState::default();

						Run(async {
							State.AddOrUpdate(1, First.clone()).await;

							assert!(
								State
									.UpdateShellType(1, "bash".to_string())
									.await
							);

							assert_eq!(
								State
									.Get(1)
									.and_then(|Terminal| Terminal.ShellType),

								Some("bash".to_string())
							);

							assert!(
								!State
									.UpdateShellType(99, "bash".to_string())
									.await
							);

							assert_eq!(State.Count(), 1);
						});
					},
				),

				Verify("update-cwd-existing-only", UpdateCwd, Family, || {
					let State = TerminalState::default();

					Run(async {
						State.AddOrUpdate(1, First.clone()).await;

						assert!(
							State.UpdateCwd(1, PathBuf::from("/tmp")).await
						);

						assert_eq!(
							State.Get(1).and_then(|Terminal| {
								Terminal.CurrentWorkingDirectory
							}),

							Some(PathBuf::from("/tmp"))
						);

						assert!(
							!State.UpdateCwd(99, PathBuf::from("/tmp")).await
						);

						assert_eq!(State.Count(), 1);
					});
				}),

				Verify(
					"auto-reply-custom-replaces-default-in-place",

					InstallAutoReply,

					Family,

					|| {
						let State = TerminalState::default();

						Run(async {
							State
								.InstallAutoReply(Rule(
									"Password:",

									"default-pw",

									false,
								))
								.await;

							assert_eq!(
								State.ReadAutoReplies(|Rules| {
									Rules
										.iter()
										.map(|Rule| Rule.Answer.clone())
										.collect::<Vec<_>>()
								}),

								vec!["default-pw".to_string()]
							);

							// A custom rule replaces a default rule with the
							// same match.
							State
								.InstallAutoReply(Rule(
									"Password:",

									"secret",

									true,
								))
								.await;

							// A default rule never replaces an existing custom
							// rule.
							State
								.InstallAutoReply(Rule(
									"Password:",

									"overwrite",

									false,
								))
								.await;

							assert_eq!(
								State.ReadAutoReplies(|Rules| {
									Rules
										.iter()
										.map(|Rule| {
											(
												Rule.Answer.clone(),

												Rule.UseCustomAnswer,
											)
										})
										.collect::<Vec<_>>()
								}),

								vec![("secret".to_string(), true)]
							);

							State
								.InstallAutoReply(Rule(
									"Confirm:", "yes", false,
								))
								.await;

							State
								.InstallAutoReply(Rule(
									"Confirm:", "always", true,
								))
								.await;

							State
								.InstallAutoReply(Rule("Other:", "done", false))
								.await;

							// A custom rule with the same match as a default
							// replaces it in place, keeping the original
							// position.
							State
								.InstallAutoReply(Rule(
									"Other:",

									"custom-done",

									true,
								))
								.await;

							assert_eq!(
								State.ReadAutoReplies(|Rules| {
									Rules
										.iter()
										.map(|Rule| Rule.Match.clone())
										.collect::<Vec<_>>()
								}),

								vec![
									"Password:".to_string(),

									"Confirm:".to_string(),

									"Other:".to_string()
								]
							);

							assert_eq!(
								State.ReadAutoReplies(|Rules| {
									Rules
										.iter()
										.map(|Rule| Rule.Answer.clone())
										.collect::<Vec<_>>()
								}),

								vec![
									"secret".to_string(),

									"always".to_string(),

									"custom-done".to_string()
								]
							);

							State.ClearAutoReplies().await;

							assert_eq!(
								State.ReadAutoReplies(|Rules| Rules.len()),

								0
							);

							// Rules are session-wide and survive terminal
							// registry changes.
							State
								.InstallAutoReply(Rule(
									"Password:",

									"again",

									false,
								))
								.await;

							State.Clear().await;

							assert_eq!(
								State.ReadAutoReplies(|Rules| Rules.len()),

								1
							);
						});
					},
				),

				Verify(
					"revived-mappings-pop-once-and-replace",

					Revived,

					Family,

					|| {
						let State = TerminalState::default();

						Run(async {
							State.InsertRevivedID(10, 3).await;

							State.InsertRevivedID(11, 4).await;

							assert_eq!(State.PopRevivedID(10).await, Some(3));

							assert_eq!(State.PopRevivedID(10).await, None);

							assert_eq!(State.PopRevivedID(11).await, Some(4));

							assert_eq!(State.PopRevivedID(11).await, None);

							assert_eq!(State.PopRevivedID(99).await, None);

							// Inserting the same old id replaces its mapping.
							State.InsertRevivedID(10, 5).await;

							State.InsertRevivedID(10, 6).await;

							assert_eq!(State.PopRevivedID(10).await, Some(6));

							// Clearing active terminals leaves revived
							// mappings and the identifier counter untouched.
							State.InsertRevivedID(20, 9).await;

							State.Clear().await;

							assert_eq!(State.PopRevivedID(20).await, Some(9));
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorTerminalState"))]
	{
		Unsupported("State::Terminals", "Terminals", "ReactorTerminalState")
	}
}
