//! # LibraryMountain::IPC::ReactorConformance::State::LanguageModelState: MainThread language-model-state reactor checks
//!
//! ## Contract
//!
//! - With `ReactorMainThread`, exercises the
//!   `MainThreadFeatures::Features::LanguageModelState` aggregate through its
//!   real per-registry handles.
//! - Representative registries run the complete CRUD/read/snapshot vocabulary:
//!   `Providers`, `ChatRequests`, `Responses` and `SelectedModels`.
//! - `AllRegistries` walks all 16 language-model registries and asserts each
//!   one is an independent reactor handle with fresh reads, insert,
//!   read-your-writes, snapshot-sharing clones and remove.
//! - Cloned-handle sharing, registry independence and concurrent writers on
//!   `ChatRequests` are checked too.
//! - Without `ReactorMainThread`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default mutex
//!   implementation is not compared in process.
//! - The remaining 12 registries are covered by the `AllRegistries` smoke check
//!   rather than the full command vocabulary; they share the same
//!   `Core::Registry::CoreRegistryRowType` handle type.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `LanguageModelState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorMainThread")]
	{
		use std::sync::Arc;

		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
				Core::Registry::CoreRegistryRowType as Registry,
				Features::LanguageModelState::FeaturesLanguageModelState as LanguageModelState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::{
			Check::Fn as Verify,
			MainThreadSupport::{Concurrent, Smoke, Vocabulary},
		};

		let Family = "LanguageModelState";

		Suite::new(
			"State::LanguageModelState",

			Family,

			vec![
				Verify(
					"providers-full-crud-vocabulary",

					"LanguageModelState::Providers",

					Family,

					|| {
						let State = LanguageModelState::default();

						Run(async move {
							Vocabulary(
								&State.Providers,

								"LanguageModelState.Providers",
							)
							.await;
						});
					},
				),

				Verify(
					"chat-requests-full-crud-vocabulary",

					"LanguageModelState::ChatRequests",

					Family,

					|| {
						let State = LanguageModelState::default();

						Run(async move {
							Vocabulary(
								&State.ChatRequests,

								"LanguageModelState.ChatRequests",
							)
							.await;
						});
					},
				),

				Verify(
					"responses-full-crud-vocabulary",

					"LanguageModelState::Responses",

					Family,

					|| {
						let State = LanguageModelState::default();

						Run(async move {
							Vocabulary(
								&State.Responses,

								"LanguageModelState.Responses",
							)
							.await;
						});
					},
				),

				Verify(
					"selected-models-full-crud-vocabulary",

					"LanguageModelState::SelectedModels",

					Family,

					|| {
						let State = LanguageModelState::default();

						Run(async move {
							Vocabulary(
								&State.SelectedModels,

								"LanguageModelState.SelectedModels",
							)
							.await;
						});
					},
				),

				Verify(
					"all-registries-support-reactor-round-trip",

					"LanguageModelState::AllRegistries",

					Family,

					|| {
						let State = LanguageModelState::default();

						Run(async move {
							let Registries:Vec<(&str, &Registry)> = vec![
								("Providers", &State.Providers),
								("Tools", &State.Tools),
								(
									"EmbeddingProviders",

									&State.EmbeddingProviders,
								),
								(
									"AIEmbeddingVectorProviders",

									&State.AIEmbeddingVectorProviders,
								),
								(
									"RelatedInformationProviders",

									&State.RelatedInformationProviders,
								),
								(
									"SettingsSearchProviders",

									&State.SettingsSearchProviders,
								),
								(
									"FileIgnoreProviders",

									&State.FileIgnoreProviders,
								),
								("ChatRequests", &State.ChatRequests),
								("Responses", &State.Responses),
								("ToolInvocations", &State.ToolInvocations),
								("SelectedModels", &State.SelectedModels),
								("Embeddings", &State.Embeddings),
								(
									"RelatedInformation",

									&State.RelatedInformation,
								),
								(
									"SettingsSearchResults",

									&State.SettingsSearchResults,
								),
								("ProxyProviders", &State.ProxyProviders),
								(
									"MCPServerDefinitionProviders",

									&State.MCPServerDefinitionProviders,
								),
							];

							Smoke(&Registries, 16, "LanguageModelState").await;
						});
					},
				),

				Verify(
					"cloned-handles-share-actor-and-registries-stay-independent",

					"LanguageModelState::Providers",

					Family,

					|| {
						let State = LanguageModelState::default();

						Run(async move {
							let Providers = State.Providers.clone();

							assert!(
								Arc::ptr_eq(
									&Providers.Snapshot(),

									&State.Providers.Snapshot()
								),

								"LanguageModelState.Providers: clones must share the latest snapshot"
							);

							Providers
								.Insert(
									"provider-shared",

									json!({ "vendor":"shared" }),
								)
								.await;

							assert_eq!(
								State.Providers.Get("provider-shared"),

								Some(json!({ "vendor":"shared" })),

								"LanguageModelState.Providers: clone write must be visible through the original handle"
							);

							assert_eq!(State.Providers.Len(), 1);

							assert_eq!(
								State.MCPServerDefinitionProviders.Len(),

								0,

								"LanguageModelState.MCPServerDefinitionProviders: registries must be independent actors"
							);

							assert_eq!(State.Tools.Len(), 0);

							assert_eq!(State.ChatRequests.Len(), 0);
						});
					},
				),

				Verify(
					"concurrent-writers-retain-every-update",

					"LanguageModelState::ChatRequests",

					Family,

					|| {
						let State = LanguageModelState::default();

						Run(async move {
							Concurrent(
								&State.ChatRequests,

								"LanguageModelState.ChatRequests",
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
			"State::LanguageModelState",

			"LanguageModelState",

			"ReactorMainThread",
		)
	}
}
