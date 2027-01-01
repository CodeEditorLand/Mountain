//! # LibraryMountain::IPC::ReactorConformance::State::TestingState: MainThread testing-state reactor checks
//!
//! ## Contract
//!
//! - With `ReactorMainThread`, exercises the
//!   `MainThreadFeatures::Testing::TestingState` aggregate through its real
//!   per-registry and per-counter handles: every one of the eleven registries
//!   (`Controllers`, `Items`, `Runs`, `Profiles`, `RunConfigs`, `Outputs`,
//!   `Coverage`, `Messages`, `Diffs`, `Retired`, `DiffSubscribers`) runs the
//!   complete CRUD/read/snapshot vocabulary and `NextRunID` mints contiguously
//!   from 1.
//! - Cloned-handle sharing, registry independence, concurrent writers on `Runs`
//!   and concurrent counter mints on `NextRunID` are checked too.
//! - Without `ReactorMainThread`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   mutex/atomic implementation is not compared in process.
//! - Pruning of completed runs (`RetainFinishedRuns`) is covered by the
//!   reactor's own unit tests, not by this conformance suite.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `TestingState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorMainThread")]
	{
		use std::sync::Arc;

		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Testing::TestingState::TestingTestingState as TestingState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::{
			Check::Fn as Verify,
			MainThreadSupport::{Concurrent, ConcurrentCounter, Counter, Vocabulary},
		};

		let Family = "TestingState";

		Suite::new(
			"State::TestingState",

			Family,

			vec![
				Verify(
					"controllers-full-crud-vocabulary",

					"TestingState::Controllers",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(
								&State.Controllers,

								"TestingState.Controllers",
							)
							.await;
						});
					},
				),

				Verify(
					"items-full-crud-vocabulary",

					"TestingState::Items",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(&State.Items, "TestingState.Items")
								.await;
						});
					},
				),

				Verify(
					"runs-full-crud-vocabulary",

					"TestingState::Runs",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(&State.Runs, "TestingState.Runs").await;
						});
					},
				),

				Verify(
					"profiles-full-crud-vocabulary",

					"TestingState::Profiles",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(
								&State.Profiles,

								"TestingState.Profiles",
							)
							.await;
						});
					},
				),

				Verify(
					"run-configs-full-crud-vocabulary",

					"TestingState::RunConfigs",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(
								&State.RunConfigs,

								"TestingState.RunConfigs",
							)
							.await;
						});
					},
				),

				Verify(
					"outputs-full-crud-vocabulary",

					"TestingState::Outputs",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(&State.Outputs, "TestingState.Outputs")
								.await;
						});
					},
				),

				Verify(
					"coverage-full-crud-vocabulary",

					"TestingState::Coverage",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(
								&State.Coverage,

								"TestingState.Coverage",
							)
							.await;
						});
					},
				),

				Verify(
					"messages-full-crud-vocabulary",

					"TestingState::Messages",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(
								&State.Messages,

								"TestingState.Messages",
							)
							.await;
						});
					},
				),

				Verify(
					"diffs-full-crud-vocabulary",

					"TestingState::Diffs",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(&State.Diffs, "TestingState.Diffs")
								.await;
						});
					},
				),

				Verify(
					"retired-full-crud-vocabulary",

					"TestingState::Retired",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(&State.Retired, "TestingState.Retired")
								.await;
						});
					},
				),

				Verify(
					"diff-subscribers-full-crud-vocabulary",

					"TestingState::DiffSubscribers",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Vocabulary(
								&State.DiffSubscribers,

								"TestingState.DiffSubscribers",
							)
							.await;
						});
					},
				),

				Verify(
					"next-run-id-mints-contiguously-from-one",

					"TestingState::NextRunID",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Counter(&State.NextRunID, "TestingState.NextRunID")
								.await;
						});
					},
				),

				Verify(
					"cloned-handles-share-actor-and-registries-stay-independent",

					"TestingState::Runs",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							let Runs = State.Runs.clone();

							assert!(
								Arc::ptr_eq(
									&Runs.Snapshot(),

									&State.Runs.Snapshot()
								),

								"TestingState.Runs: clones must share the latest snapshot"
							);

							Runs.Insert(
								"run-shared",

								json!({ "runId":"run-shared" }),
							)
							.await;

							assert_eq!(
								State.Runs.Get("run-shared"),

								Some(json!({ "runId":"run-shared" })),

								"TestingState.Runs: clone write must be visible through the original handle"
							);

							assert_eq!(State.Runs.Len(), 1);

							assert_eq!(
								State.Controllers.Len(),

								0,

								"TestingState.Controllers: registries must be independent actors"
							);

							assert_eq!(State.Items.Len(), 0);

							assert_eq!(State.Profiles.Len(), 0);
						});
					},
				),

				Verify(
					"concurrent-writers-retain-every-update",

					"TestingState::Runs",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							Concurrent(&State.Runs, "TestingState.Runs").await;
						});
					},
				),

				Verify(
					"concurrent-counter-mints-are-unique-and-contiguous",

					"TestingState::NextRunID",

					Family,

					|| {
						let State = TestingState::default();

						Run(async move {
							ConcurrentCounter(
								&State.NextRunID,

								"TestingState.NextRunID",
							)
							.await;
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorMainThread"))]
	{
		Unsupported("State::TestingState", "TestingState", "ReactorMainThread")
	}
}
