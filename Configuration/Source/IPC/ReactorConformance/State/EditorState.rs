//! # LibraryMountain::IPC::ReactorConformance::State::EditorState: MainThread editor-state reactor checks
//!
//! ## Contract
//!
//! - With `ReactorMainThread`, exercises the
//!   `MainThreadFeatures::Features::EditorState` aggregate through its real
//!   per-registry and per-counter handles: every one of the six registries
//!   (`Tabs`, `Groups`, `Insets`, `DecorationTypes`, `TextEditors`,
//!   `DiffInformation`) runs the complete CRUD/read/snapshot vocabulary and
//!   every one of the three counters (`NextTabID`, `NextInsetID`,
//!   `NextGroupID`) mints contiguously from 1.
//! - Cloned-handle sharing, registry independence, concurrent writers on `Tabs`
//!   and concurrent counter mints on `NextTabID` are checked too.
//! - Without `ReactorMainThread`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   mutex/atomic implementation is not compared in process.
//! - Higher-level editor effects that compose these registries are covered by
//!   their own suites, not here.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `EditorState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorMainThread")]
	{
		use std::sync::Arc;

		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::EditorState::FeaturesEditorState as EditorState,
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::{
			Check::Fn as Verify,
			MainThreadSupport::{Concurrent, ConcurrentCounter, Counter, Vocabulary},
		};

		let Family = "EditorState";

		Suite::new(
			"State::EditorState",

			Family,

			vec![
				Verify(
					"tabs-full-crud-vocabulary",

					"EditorState::Tabs",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Vocabulary(&State.Tabs, "EditorState.Tabs").await;
						});
					},
				),

				Verify(
					"groups-full-crud-vocabulary",

					"EditorState::Groups",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Vocabulary(&State.Groups, "EditorState.Groups")
								.await;
						});
					},
				),

				Verify(
					"insets-full-crud-vocabulary",

					"EditorState::Insets",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Vocabulary(&State.Insets, "EditorState.Insets")
								.await;
						});
					},
				),

				Verify(
					"decoration-types-full-crud-vocabulary",

					"EditorState::DecorationTypes",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Vocabulary(
								&State.DecorationTypes,

								"EditorState.DecorationTypes",
							)
							.await;
						});
					},
				),

				Verify(
					"text-editors-full-crud-vocabulary",

					"EditorState::TextEditors",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Vocabulary(
								&State.TextEditors,

								"EditorState.TextEditors",
							)
							.await;
						});
					},
				),

				Verify(
					"diff-information-full-crud-vocabulary",

					"EditorState::DiffInformation",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Vocabulary(
								&State.DiffInformation,

								"EditorState.DiffInformation",
							)
							.await;
						});
					},
				),

				Verify(
					"next-tab-id-mints-contiguously-from-one",

					"EditorState::NextTabID",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Counter(&State.NextTabID, "EditorState.NextTabID")
								.await;
						});
					},
				),

				Verify(
					"next-inset-id-mints-contiguously-from-one",

					"EditorState::NextInsetID",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Counter(
								&State.NextInsetID,

								"EditorState.NextInsetID",
							)
							.await;
						});
					},
				),

				Verify(
					"next-group-id-mints-contiguously-from-one",

					"EditorState::NextGroupID",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Counter(
								&State.NextGroupID,

								"EditorState.NextGroupID",
							)
							.await;
						});
					},
				),

				Verify(
					"cloned-handles-share-actor-and-registries-stay-independent",

					"EditorState::Tabs",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							let Tabs = State.Tabs.clone();

							assert!(
								Arc::ptr_eq(
									&Tabs.Snapshot(),

									&State.Tabs.Snapshot()
								),

								"EditorState.Tabs: clones must share the latest snapshot"
							);

							Tabs.Insert(
								"tab-shared",

								json!({ "id":"tab-shared" }),
							)
							.await;

							assert_eq!(
								State.Tabs.Get("tab-shared"),

								Some(json!({ "id":"tab-shared" })),

								"EditorState.Tabs: clone write must be visible through the original handle"
							);

							assert_eq!(State.Tabs.Len(), 1);

							assert_eq!(
								State.Groups.Len(),

								0,

								"EditorState.Groups: registries must be independent actors"
							);

							assert_eq!(State.TextEditors.Len(), 0);

							assert_eq!(State.Insets.Len(), 0);
						});
					},
				),

				Verify(
					"concurrent-writers-retain-every-update",

					"EditorState::Tabs",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							Concurrent(&State.Tabs, "EditorState.Tabs").await;
						});
					},
				),

				Verify(
					"concurrent-counter-mints-are-unique-and-contiguous",

					"EditorState::NextTabID",

					Family,

					|| {
						let State = EditorState::default();

						Run(async move {
							ConcurrentCounter(
								&State.NextTabID,

								"EditorState.NextTabID",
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
		Unsupported("State::EditorState", "EditorState", "ReactorMainThread")
	}
}
