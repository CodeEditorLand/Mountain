//! # LibraryMountain::IPC::ReactorConformance::State::TestProviderState: test-provider reactor checks
//!
//! ## Contract
//!
//! - With `ReactorTestProvider`, exercises controller and active-run insertion,
//!   replacement, removal, unregistration, status updates, result merging,
//!   snapshot reads and clone sharing through the real `TestProviderState`
//!   handle.
//! - Without it, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented semantics; the default non-reactor
//!   path is compiled out under this feature and is not compared in process.
//! - Records are built directly from the public `Environment::TestProvider`
//!   types; each check uses a fresh handle and check-specific identifiers.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `TestProviderState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorTestProvider")]
	{
		use std::sync::Arc;

		use bbtree::unsync::BBTreeMap;

		use crate::{
			ApplicationState::State::TestProviderState::StateTestProviderState as TestProviderState,
			Environment::TestProvider::{
				TestControllerState,
				TestResult,
				TestRun,
				TestRunStatus,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::Check::Fn as Verify;

		let Family = "TestProviderState";

		let Controllers = "TestProviderState::Controllers";

		let InsertController = "TestProviderState::InsertController";

		let RemoveController = "TestProviderState::RemoveController";

		let UnregisterController = "TestProviderState::UnregisterController";

		let InsertRun = "TestProviderState::InsertRun";

		let RemoveRun = "TestProviderState::RemoveRun";

		let UpdateRunStatus = "TestProviderState::UpdateRunStatus";

		let StoreTestResults = "TestProviderState::StoreTestResults";

		let Read = "TestProviderState::Read";

		let Controller = |Identifier:&str, Label:&str, SideCar:Option<&str>| {
			TestControllerState::TestProviderTestControllerState {
				ControllerIdentifier:Identifier.to_string(),

				Label:Label.to_string(),

				SideCarIdentifier:SideCar.map(str::to_string),

				IsActive:true,

				SupportedTestTypes:vec![
					"unit".to_string(),

					"integration".to_string(),
				],
			}
		};

		let QueuedRun = |Identifier:&str, ControllerIdentifier:&str| {
			TestRun::TestProviderTestRun {
				RunIdentifier:Identifier.to_string(),

				ControllerIdentifier:ControllerIdentifier.to_string(),

				Status:TestRunStatus::TestProviderTestRunStatusEnumType::Queued,

				StartedAt:Hosted::Time::Now_Millis::Fn(),

				Results:BBTreeMap::new(),
			}
		};

		let Outcome = |TestIdentifier:&str, Status:TestRunStatus::TestProviderTestRunStatusEnumType| {
			TestResult::TestProviderTestResultRowType {
				TestIdentifier:TestIdentifier.to_string(),

				FullName:format!("suite::{TestIdentifier}"),

				Status,

				DurationMs:Some(1),

				ErrorMessage:None,

				StackTrace:None,
			}
		};

		Suite::new(
			"State::TestProviderState",

			Family,

			vec![
				Verify(
					"default-and-new-start-empty",

					Controllers,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = &State.Handle;

						assert!(Handle.Controllers().is_empty());

						assert!(Handle.ActiveRuns().is_empty());

						assert!(
							Handle.Controller("tp.default.missing").is_none()
						);

						assert!(Handle.Run("tp.default.missing").is_none());

						assert!(
							!Handle.ContainsController("tp.default.missing")
						);

						assert!(Handle.Read(|Snapshot| {
							Snapshot.Controllers.is_empty()

								&& Snapshot.ActiveRuns.is_empty()
						}));

						assert!(Handle.Snapshot().Controllers.is_empty());

						assert!(Handle.Snapshot().ActiveRuns.is_empty());

						let Constructed = TestProviderState::new();

						assert!(Constructed.Handle.Controllers().is_empty());

						assert!(Constructed.Handle.ActiveRuns().is_empty());
					},
				),

				Verify(
					"inserts-and-replaces-by-identifier",

					InsertController,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = State.Handle.clone();

						Run(async {
							assert!(Handle.Controllers().is_empty());

							Handle
								.InsertController(
									"tp.insert.alpha".to_string(),

									Controller(
										"tp.insert.alpha",

										"Alpha",

										Some("cocoon-one"),
									),
								)
								.await;

							Handle
								.InsertController(
									"tp.insert.beta".to_string(),

									Controller("tp.insert.beta", "Beta", None),
								)
								.await;

							assert_eq!(Handle.Controllers().len(), 2);

							assert!(
								Handle.ContainsController("tp.insert.alpha")
							);

							assert!(
								Handle.ContainsController("tp.insert.beta")
							);

							assert!(
								!Handle.ContainsController("tp.insert.gamma")
							);

							// Replacing an existing identifier must not add a
							// second entry.
							Handle
								.InsertController(
									"tp.insert.alpha".to_string(),

									Controller(
										"tp.insert.alpha",

										"Alpha Reloaded",

										Some("cocoon-two"),
									),
								)
								.await;

							assert_eq!(Handle.Controllers().len(), 2);

							let Replaced = Handle
								.Controller("tp.insert.alpha")
								.expect("replaced controller");

							assert_eq!(
								Replaced.ControllerIdentifier,

								"tp.insert.alpha"
							);

							assert_eq!(Replaced.Label, "Alpha Reloaded");

							assert_eq!(
								Replaced.SideCarIdentifier,

								Some("cocoon-two".to_string())
							);

							assert!(Replaced.IsActive);

							assert_eq!(
								Replaced.SupportedTestTypes,

								vec![
									"unit".to_string(),

									"integration".to_string()
								]
							);

							let Beta = Handle
								.Controller("tp.insert.beta")
								.expect("beta controller");

							assert_eq!(Beta.Label, "Beta");

							assert_eq!(Beta.SideCarIdentifier, None);

							assert_eq!(
								Handle.Read(|Snapshot| {
									Snapshot.Controllers.len()
								}),

								2
							);

							assert!(Handle.Run("tp.insert.alpha").is_none());
						});
					},
				),

				Verify(
					"remove-keeps-owned-runs",

					RemoveController,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = State.Handle.clone();

						Run(async {
							Handle
								.InsertController(
									"tp.remove.alpha".to_string(),

									Controller(
										"tp.remove.alpha",

										"Alpha",

										None,
									),
								)
								.await;

							Handle
								.InsertController(
									"tp.remove.beta".to_string(),

									Controller("tp.remove.beta", "Beta", None),
								)
								.await;

							Handle
								.InsertRun(
									"tp.remove.run-a1".to_string(),

									QueuedRun(
										"tp.remove.run-a1",

										"tp.remove.alpha",
									),
								)
								.await;

							Handle
								.InsertRun(
									"tp.remove.run-a2".to_string(),

									QueuedRun(
										"tp.remove.run-a2",

										"tp.remove.alpha",
									),
								)
								.await;

							Handle
								.InsertRun(
									"tp.remove.run-b1".to_string(),

									QueuedRun(
										"tp.remove.run-b1",

										"tp.remove.beta",
									),
								)
								.await;

							Handle.RemoveController("tp.remove.missing").await;

							assert_eq!(Handle.Controllers().len(), 2);

							assert_eq!(Handle.ActiveRuns().len(), 3);

							// Removing a controller alone leaves its active
							// runs intact.
							Handle.RemoveController("tp.remove.beta").await;

							assert!(
								!Handle.ContainsController("tp.remove.beta")
							);

							assert!(
								Handle.Controller("tp.remove.beta").is_none()
							);

							assert_eq!(Handle.Controllers().len(), 1);

							assert_eq!(Handle.ActiveRuns().len(), 3);

							assert!(Handle.Run("tp.remove.run-b1").is_some());

							Handle.RemoveController("tp.remove.alpha").await;

							assert!(Handle.Controllers().is_empty());

							assert_eq!(Handle.ActiveRuns().len(), 3);

							assert!(Handle.Run("tp.remove.run-a1").is_some());
						});
					},
				),

				Verify(
					"unregister-drops-controller-and-its-runs",

					UnregisterController,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = State.Handle.clone();

						Run(async {
							Handle
								.InsertController(
									"tp.unregister.alpha".to_string(),

									Controller(
										"tp.unregister.alpha",

										"Alpha",

										None,
									),
								)
								.await;

							Handle
								.InsertController(
									"tp.unregister.beta".to_string(),

									Controller(
										"tp.unregister.beta",

										"Beta",

										None,
									),
								)
								.await;

							Handle
								.InsertRun(
									"tp.unregister.run-a1".to_string(),

									QueuedRun(
										"tp.unregister.run-a1",

										"tp.unregister.alpha",
									),
								)
								.await;

							Handle
								.InsertRun(
									"tp.unregister.run-a2".to_string(),

									QueuedRun(
										"tp.unregister.run-a2",

										"tp.unregister.alpha",
									),
								)
								.await;

							Handle
								.InsertRun(
									"tp.unregister.run-b1".to_string(),

									QueuedRun(
										"tp.unregister.run-b1",

										"tp.unregister.beta",
									),
								)
								.await;

							Handle
								.UnregisterController("tp.unregister.missing")
								.await;

							assert_eq!(Handle.Controllers().len(), 2);

							assert_eq!(Handle.ActiveRuns().len(), 3);

							Handle
								.UnregisterController("tp.unregister.alpha")
								.await;

							assert!(
								!Handle
									.ContainsController("tp.unregister.alpha")
							);

							assert!(
								Handle
									.Controller("tp.unregister.alpha")
									.is_none()
							);

							assert_eq!(Handle.Controllers().len(), 1);

							assert!(
								Handle.ContainsController("tp.unregister.beta")
							);

							assert_eq!(Handle.ActiveRuns().len(), 1);

							assert!(
								Handle.Run("tp.unregister.run-a1").is_none()
							);

							assert!(
								Handle.Run("tp.unregister.run-a2").is_none()
							);

							assert!(
								Handle.Run("tp.unregister.run-b1").is_some()
							);
						});
					},
				),

				Verify(
					"inserts-and-replaces-whole-run-record",

					InsertRun,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = State.Handle.clone();

						Run(async {
							Handle
								.InsertRun(
									"tp.insert-run.r1".to_string(),

									QueuedRun(
										"tp.insert-run.r1",

										"tp.insert-run.controller",
									),
								)
								.await;

							assert_eq!(Handle.ActiveRuns().len(), 1);

							let Stored = Handle
								.Run("tp.insert-run.r1")
								.expect("stored run");

							assert_eq!(
								Stored.RunIdentifier,

								"tp.insert-run.r1"
							);

							assert_eq!(
								Stored.ControllerIdentifier,

								"tp.insert-run.controller"
							);

							assert_eq!(
								Stored.Status,

								TestRunStatus::TestProviderTestRunStatusEnumType::Queued
							);

							assert!(Stored.Results.is_empty());

							assert!(
								Handle
									.UpdateRunStatus(
										"tp.insert-run.r1",

										TestRunStatus::TestProviderTestRunStatusEnumType::Running,
									)
									.await
							);

							assert!(
								Handle
									.StoreTestResults(
										"tp.insert-run.r1",

										vec![Outcome(
											"tp.insert-run.test-one",

											TestRunStatus::TestProviderTestRunStatusEnumType::Passed,
										)],
									)
									.await
							);

							assert_eq!(
								Handle
									.Run("tp.insert-run.r1")
									.map(|Run| Run.Status),

								Some(TestRunStatus::TestProviderTestRunStatusEnumType::Running)
							);

							assert_eq!(
								Handle
									.Run("tp.insert-run.r1")
									.map(|Run| Run.Results.len()),

								Some(1)
							);

							// Re-inserting an existing identifier replaces the
							// whole record.
							Handle
								.InsertRun(
									"tp.insert-run.r1".to_string(),

									QueuedRun(
										"tp.insert-run.r1",

										"tp.insert-run.other",
									),
								)
								.await;

							let Replaced = Handle
								.Run("tp.insert-run.r1")
								.expect("replaced run");

							assert_eq!(
								Replaced.ControllerIdentifier,

								"tp.insert-run.other"
							);

							assert_eq!(
								Replaced.Status,

								TestRunStatus::TestProviderTestRunStatusEnumType::Queued
							);

							assert!(Replaced.Results.is_empty());

							assert_eq!(Handle.ActiveRuns().len(), 1);

							Handle
								.InsertRun(
									"tp.insert-run.r2".to_string(),

									QueuedRun(
										"tp.insert-run.r2",

										"tp.insert-run.other",
									),
								)
								.await;

							assert_eq!(Handle.ActiveRuns().len(), 2);
						});
					},
				),

				Verify(
					"remove-drops-only-target-run",

					RemoveRun,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = State.Handle.clone();

						Run(async {
							Handle
								.InsertRun(
									"tp.remove-run.r1".to_string(),

									QueuedRun(
										"tp.remove-run.r1",

										"tp.remove-run.controller",
									),
								)
								.await;

							Handle
								.InsertRun(
									"tp.remove-run.r2".to_string(),

									QueuedRun(
										"tp.remove-run.r2",

										"tp.remove-run.controller",
									),
								)
								.await;

							Handle.RemoveRun("tp.remove-run.missing").await;

							assert_eq!(Handle.ActiveRuns().len(), 2);

							Handle.RemoveRun("tp.remove-run.r1").await;

							assert!(Handle.Run("tp.remove-run.r1").is_none());

							assert!(Handle.Run("tp.remove-run.r2").is_some());

							assert_eq!(Handle.ActiveRuns().len(), 1);

							Handle.RemoveRun("tp.remove-run.r2").await;

							assert!(Handle.ActiveRuns().is_empty());

							assert!(Handle.Run("tp.remove-run.r2").is_none());
						});
					},
				),

				Verify(
					"updates-existing-status-only",

					UpdateRunStatus,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = State.Handle.clone();

						Run(async {
							Handle
								.InsertRun(
									"tp.status.r1".to_string(),

									QueuedRun(
										"tp.status.r1",

										"tp.status.controller",
									),
								)
								.await;

							assert!(
								Handle
									.UpdateRunStatus(
										"tp.status.r1",

										TestRunStatus::TestProviderTestRunStatusEnumType::Running,
									)
									.await
							);

							assert_eq!(
								Handle
									.Run("tp.status.r1")
									.map(|Run| Run.Status),

								Some(TestRunStatus::TestProviderTestRunStatusEnumType::Running)
							);

							assert!(
								Handle
									.UpdateRunStatus(
										"tp.status.r1",

										TestRunStatus::TestProviderTestRunStatusEnumType::Failed,
									)
									.await
							);

							assert_eq!(
								Handle
									.Run("tp.status.r1")
									.map(|Run| Run.Status),

								Some(TestRunStatus::TestProviderTestRunStatusEnumType::Failed)
							);

							let Before = Handle.Snapshot();

							assert!(
								!Handle
									.UpdateRunStatus(
										"tp.status.missing",

										TestRunStatus::TestProviderTestRunStatusEnumType::Passed,
									)
									.await
							);

							assert!(
								Arc::ptr_eq(&Before, &Handle.Snapshot()),

								"unknown run must not publish a snapshot"
							);

							assert!(Handle.Run("tp.status.missing").is_none());

							assert_eq!(Handle.ActiveRuns().len(), 1);
						});
					},
				),

				Verify(
					"merges-and-replaces-results-by-test-id",

					StoreTestResults,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = State.Handle.clone();

						Run(async {
							Handle
								.InsertRun(
									"tp.results.r1".to_string(),

									QueuedRun(
										"tp.results.r1",

										"tp.results.controller",
									),
								)
								.await;

							assert!(
								Handle
									.StoreTestResults(
										"tp.results.r1",

										vec![
											Outcome(
												"tp.results.test-one",

												TestRunStatus::TestProviderTestRunStatusEnumType::Passed,
											),

											Outcome(
												"tp.results.test-two",

												TestRunStatus::TestProviderTestRunStatusEnumType::Failed,
											),
										],
									)
									.await
							);

							let Stored = Handle
								.Run("tp.results.r1")
								.expect("stored run");

							assert_eq!(Stored.Results.len(), 2);

							assert_eq!(
								Stored
									.Results
									.get("tp.results.test-one")
									.map(|Result| Result.Status),

								Some(TestRunStatus::TestProviderTestRunStatusEnumType::Passed)
							);

							assert_eq!(
								Stored
									.Results
									.get("tp.results.test-two")
									.map(|Result| Result.Status),

								Some(TestRunStatus::TestProviderTestRunStatusEnumType::Failed)
							);

							assert_eq!(
								Stored
									.Results
									.get("tp.results.test-one")
									.map(|Result| Result.FullName.clone()),

								Some("suite::tp.results.test-one".to_string())
							);

							// Re-storing an existing test identifier replaces
							// only that result.
							assert!(
								Handle
									.StoreTestResults(
										"tp.results.r1",

										vec![Outcome(
											"tp.results.test-one",

											TestRunStatus::TestProviderTestRunStatusEnumType::Errored,
										)],
									)
									.await
							);

							let Replaced = Handle
								.Run("tp.results.r1")
								.expect("stored run");

							assert_eq!(Replaced.Results.len(), 2);

							assert_eq!(
								Replaced
									.Results
									.get("tp.results.test-one")
									.map(|Result| Result.Status),

								Some(TestRunStatus::TestProviderTestRunStatusEnumType::Errored)
							);

							assert_eq!(
								Replaced
									.Results
									.get("tp.results.test-two")
									.map(|Result| Result.Status),

								Some(TestRunStatus::TestProviderTestRunStatusEnumType::Failed)
							);

							// An empty result list on an existing run succeeds
							// without changing it.
							assert!(
								Handle
									.StoreTestResults(
										"tp.results.r1",

										Vec::new()
									)
									.await
							);

							assert_eq!(
								Handle
									.Run("tp.results.r1")
									.map(|Run| Run.Results.len()),

								Some(2)
							);

							let Before = Handle.Snapshot();

							assert!(
								!Handle
									.StoreTestResults(
										"tp.results.missing",

										vec![Outcome(
											"tp.results.test-x",

											TestRunStatus::TestProviderTestRunStatusEnumType::Passed,
										)],
									)
									.await
							);

							assert!(
								Arc::ptr_eq(&Before, &Handle.Snapshot()),

								"unknown run must not publish a snapshot"
							);

							assert!(Handle.Run("tp.results.missing").is_none());
						});
					},
				),

				Verify(
					"snapshots-reflect-writes-and-clones-share",

					Read,

					Family,

					|| {
						let State = TestProviderState::default();

						let Handle = State.Handle.clone();

						Run(async {
							let Before = Handle.Snapshot();

							assert!(Before.Controllers.is_empty());

							assert!(Before.ActiveRuns.is_empty());

							Handle
								.InsertController(
									"tp.read.controller".to_string(),

									Controller(
										"tp.read.controller",

										"Read Controller",

										Some("cocoon-read"),
									),
								)
								.await;

							assert!(
								Handle.ContainsController("tp.read.controller")
							);

							assert_eq!(
								Handle
									.Controller("tp.read.controller")
									.map(|Controller| Controller.Label),

								Some("Read Controller".to_string())
							);

							assert_eq!(
								Handle.Read(|Snapshot| {
									Snapshot.Controllers.len()
								}),

								1
							);

							// A previously published snapshot stays immutable.
							assert!(Before.Controllers.is_empty());

							assert!(Before.ActiveRuns.is_empty());

							let AfterController = Handle.Snapshot();

							assert!(!Arc::ptr_eq(&Before, &AfterController));

							assert_eq!(AfterController.Controllers.len(), 1);

							Handle
								.InsertRun(
									"tp.read.run".to_string(),

									QueuedRun(
										"tp.read.run",

										"tp.read.controller",
									),
								)
								.await;

							assert_eq!(
								Handle.Run("tp.read.run").map(|Run| Run.Status),

								Some(TestRunStatus::TestProviderTestRunStatusEnumType::Queued)
							);

							assert!(AfterController.ActiveRuns.is_empty());

							assert_eq!(
								Handle
									.Read(|Snapshot| Snapshot.ActiveRuns.len()),

								1
							);

							assert_eq!(Handle.ActiveRuns().len(), 1);

							// Clones share the latest snapshot and the actor.
							let Clone = State.Handle.clone();

							assert!(Arc::ptr_eq(
								&Handle.Snapshot(),

								&Clone.Snapshot()
							));

							Clone
								.InsertController(
									"tp.read.clone-controller".to_string(),

									Controller(
										"tp.read.clone-controller",

										"Clone Controller",

										None,
									),
								)
								.await;

							assert!(Handle.ContainsController(
								"tp.read.clone-controller"
							));

							assert!(Arc::ptr_eq(
								&Handle.Snapshot(),

								&Clone.Snapshot()
							));

							Clone.RemoveRun("tp.read.run").await;

							assert!(Handle.Run("tp.read.run").is_none());

							assert!(Arc::ptr_eq(
								&Handle.Snapshot(),

								&Clone.Snapshot()
							));
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorTestProvider"))]
	{
		Unsupported(
			"State::TestProviderState",

			"TestProviderState",

			"ReactorTestProvider",
		)
	}
}
