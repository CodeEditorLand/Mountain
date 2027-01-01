//! # LibraryMountain::IPC::ReactorConformance::State::NotebookState: MainThread notebook-state reactor checks
//!
//! ## Contract
//!
//! - With `ReactorMainThread`, exercises the
//!   `MainThreadFeatures::Features::NotebookState` aggregate through its real
//!   per-registry and per-counter handles.
//! - Representative registries run the complete CRUD/read/snapshot vocabulary:
//!   `Documents`, `Kernels`, `Executions` and `KernelMessages`.
//! - `AllRegistries` walks all 16 notebook registries and asserts each one is
//!   an independent reactor handle with fresh reads, insert, read-your-writes,
//!   snapshot-sharing clones and remove.
//! - All three counters (`NextEditorID`, `NextDocumentID`, `NextMessagingID`)
//!   mint contiguously from 1; concurrent counter mints on `NextDocumentID` are
//!   checked too.
//! - Cloned-handle sharing, registry independence and concurrent writers on
//!   `Documents` are checked too.
//! - Without `ReactorMainThread`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   mutex/atomic implementation is not compared in process.
//! - The remaining 12 registries are covered by the `AllRegistries` smoke check
//!   rather than the full command vocabulary; they share the same
//!   `Core::Registry::CoreRegistryRowType` handle type.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `NotebookState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorMainThread")]
	{
		use std::sync::Arc;

		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
				Core::Registry::CoreRegistryRowType as Registry,
				Features::NotebookState::FeaturesNotebookState as NotebookState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::{
			Check::Fn as Verify,
			MainThreadSupport::{Concurrent, ConcurrentCounter, Counter, Smoke, Vocabulary},
		};

		let Family = "NotebookState";

		Suite::new(
			"State::NotebookState",

			Family,

			vec![
				Verify(
					"documents-full-crud-vocabulary",

					"NotebookState::Documents",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							Vocabulary(
								&State.Documents,

								"NotebookState.Documents",
							)
							.await;
						});
					},
				),

				Verify(
					"kernels-full-crud-vocabulary",

					"NotebookState::Kernels",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							Vocabulary(&State.Kernels, "NotebookState.Kernels")
								.await;
						});
					},
				),

				Verify(
					"executions-full-crud-vocabulary",

					"NotebookState::Executions",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							Vocabulary(
								&State.Executions,

								"NotebookState.Executions",
							)
							.await;
						});
					},
				),

				Verify(
					"kernel-messages-full-crud-vocabulary",

					"NotebookState::KernelMessages",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							Vocabulary(
								&State.KernelMessages,

								"NotebookState.KernelMessages",
							)
							.await;
						});
					},
				),

				Verify(
					"all-registries-support-reactor-round-trip",

					"NotebookState::AllRegistries",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							let Registries:Vec<(&str, &Registry)> = vec![
								("Documents", &State.Documents),
								("Editors", &State.Editors),
								("Kernels", &State.Kernels),
								(
									"KernelDetectionTasks",

									&State.KernelDetectionTasks,
								),
								(
									"KernelSourceActionProviders",

									&State.KernelSourceActionProviders,
								),
								(
									"KernelSourceActions",

									&State.KernelSourceActions,
								),
								("Executions", &State.Executions),
								(
									"NotebookExecutions",

									&State.NotebookExecutions,
								),
								("Variables", &State.Variables),
								("Serializers", &State.Serializers),
								(
									"CellStatusBarProviders",

									&State.CellStatusBarProviders,
								),
								(
									"CellStatusBarEvents",

									&State.CellStatusBarEvents,
								),
								("KernelMessages", &State.KernelMessages),
								("RendererMessages", &State.RendererMessages),
								("Controllers", &State.Controllers),
								("Renderers", &State.Renderers),
							];

							Smoke(&Registries, 16, "NotebookState").await;
						});
					},
				),

				Verify(
					"next-editor-id-mints-contiguously-from-one",

					"NotebookState::NextEditorID",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							Counter(
								&State.NextEditorID,

								"NotebookState.NextEditorID",
							)
							.await;
						});
					},
				),

				Verify(
					"next-document-id-mints-contiguously-from-one",

					"NotebookState::NextDocumentID",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							Counter(
								&State.NextDocumentID,

								"NotebookState.NextDocumentID",
							)
							.await;
						});
					},
				),

				Verify(
					"next-messaging-id-mints-contiguously-from-one",

					"NotebookState::NextMessagingID",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							Counter(
								&State.NextMessagingID,

								"NotebookState.NextMessagingID",
							)
							.await;
						});
					},
				),

				Verify(
					"cloned-handles-share-actor-and-registries-stay-independent",

					"NotebookState::Documents",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							let Documents = State.Documents.clone();

							assert!(
								Arc::ptr_eq(
									&Documents.Snapshot(),

									&State.Documents.Snapshot()
								),

								"NotebookState.Documents: clones must share the latest snapshot"
							);

							Documents
								.Insert(
									"file:///shared.ipynb",

									json!({ "uri":"file:///shared.ipynb" }),
								)
								.await;

							assert_eq!(
								State.Documents.Get("file:///shared.ipynb"),

								Some(json!({ "uri":"file:///shared.ipynb" })),

								"NotebookState.Documents: clone write must be visible through the original handle"
							);

							assert_eq!(State.Documents.Len(), 1);

							assert_eq!(
								State.Renderers.Len(),

								0,

								"NotebookState.Renderers: registries must be independent actors"
							);

							assert_eq!(State.Kernels.Len(), 0);

							assert_eq!(State.Executions.Len(), 0);
						});
					},
				),

				Verify(
					"concurrent-writers-retain-every-update",

					"NotebookState::Documents",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							Concurrent(
								&State.Documents,

								"NotebookState.Documents",
							)
							.await;
						});
					},
				),

				Verify(
					"concurrent-counter-mints-are-unique-and-contiguous",

					"NotebookState::NextDocumentID",

					Family,

					|| {
						let State = NotebookState::default();

						Run(async move {
							ConcurrentCounter(
								&State.NextDocumentID,

								"NotebookState.NextDocumentID",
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
		Unsupported(
			"State::NotebookState",

			"NotebookState",

			"ReactorMainThread",
		)
	}
}
