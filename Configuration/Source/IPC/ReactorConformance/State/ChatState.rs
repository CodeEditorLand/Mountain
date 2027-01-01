//! # LibraryMountain::IPC::ReactorConformance::State::ChatState: MainThread chat-state reactor checks
//!
//! ## Contract
//!
//! - With `ReactorMainThread`, exercises the
//!   `MainThreadFeatures::Features::ChatState` aggregate through its real
//!   per-registry handles.
//! - Representative registries run the complete CRUD/read/snapshot vocabulary:
//!   `Agents`, `Sessions`, `SessionItems` and `ContextItems`.
//! - `AllRegistries` walks all 28 chat registries and asserts each one is an
//!   independent reactor handle with fresh reads, insert, read-your-writes,
//!   snapshot-sharing clones and remove.
//! - Cloned-handle sharing, registry independence and concurrent writers on
//!   `Agents` are checked too.
//! - Without `ReactorMainThread`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default mutex
//!   implementation is not compared in process.
//! - The remaining 24 registries are covered by the `AllRegistries` smoke check
//!   rather than the full command vocabulary; they share the same
//!   `Core::Registry::CoreRegistryRowType` handle type.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `ChatState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorMainThread")]
	{
		use std::sync::Arc;

		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
				Core::Registry::CoreRegistryRowType as Registry,
				Features::ChatState::FeaturesChatState as ChatState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::{
			Check::Fn as Verify,
			MainThreadSupport::{Concurrent, Smoke, Vocabulary},
		};

		let Family = "ChatState";

		Suite::new(
			"State::ChatState",

			Family,

			vec![
				Verify(
					"agents-full-crud-vocabulary",

					"ChatState::Agents",

					Family,

					|| {
						let State = ChatState::default();

						Run(async move {
							Vocabulary(&State.Agents, "ChatState.Agents").await;
						});
					},
				),

				Verify(
					"sessions-full-crud-vocabulary",

					"ChatState::Sessions",

					Family,

					|| {
						let State = ChatState::default();

						Run(async move {
							Vocabulary(&State.Sessions, "ChatState.Sessions")
								.await;
						});
					},
				),

				Verify(
					"session-items-full-crud-vocabulary",

					"ChatState::SessionItems",

					Family,

					|| {
						let State = ChatState::default();

						Run(async move {
							Vocabulary(
								&State.SessionItems,

								"ChatState.SessionItems",
							)
							.await;
						});
					},
				),

				Verify(
					"context-items-full-crud-vocabulary",

					"ChatState::ContextItems",

					Family,

					|| {
						let State = ChatState::default();

						Run(async move {
							Vocabulary(
								&State.ContextItems,

								"ChatState.ContextItems",
							)
							.await;
						});
					},
				),

				Verify(
					"all-registries-support-reactor-round-trip",

					"ChatState::AllRegistries",

					Family,

					|| {
						let State = ChatState::default();

						Run(async move {
							let Registries:Vec<(&str, &Registry)> = vec![
								("Agents", &State.Agents),
								(
									"AgentCompletionsProviders",

									&State.AgentCompletionsProviders,
								),
								(
									"ParticipantDetectionProviders",

									&State.ParticipantDetectionProviders,
								),
								(
									"SessionCustomizationProviders",

									&State.SessionCustomizationProviders,
								),
								(
									"PromptFileProviders",

									&State.PromptFileProviders,
								),
								(
									"SessionItemControllers",

									&State.SessionItemControllers,
								),
								(
									"SessionContentProviders",

									&State.SessionContentProviders,
								),
								("ContextProviders", &State.ContextProviders),
								("ContextItems", &State.ContextItems),
								("DebugLogProviders", &State.DebugLogProviders),
								("DebugEvents", &State.DebugEvents),
								("OutputRenderers", &State.OutputRenderers),
								("StatusEntries", &State.StatusEntries),
								("Quotas", &State.Quotas),
								("Sessions", &State.Sessions),
								(
									"SessionInputStates",

									&State.SessionInputStates,
								),
								("Customizations", &State.Customizations),
								("PromptFiles", &State.PromptFiles),
								("Notifications", &State.Notifications),
								(
									"CoreDebugSubscriptions",

									&State.CoreDebugSubscriptions,
								),
								("ActiveChatSession", &State.ActiveChatSession),
								("CustomAgents", &State.CustomAgents),
								("Instructions", &State.Instructions),
								("Skills", &State.Skills),
								("SlashCommands", &State.SlashCommands),
								("Hooks", &State.Hooks),
								("Plugins", &State.Plugins),
								("SessionItems", &State.SessionItems),
							];

							Smoke(&Registries, 28, "ChatState").await;
						});
					},
				),

				Verify(
					"cloned-handles-share-actor-and-registries-stay-independent",

					"ChatState::Agents",

					Family,

					|| {
						let State = ChatState::default();

						Run(async move {
							let Agents = State.Agents.clone();

							assert!(
								Arc::ptr_eq(
									&Agents.Snapshot(),

									&State.Agents.Snapshot()
								),

								"ChatState.Agents: clones must share the latest snapshot"
							);

							Agents
								.Insert(
									"agent-shared",

									json!({ "handle":"agent-shared" }),
								)
								.await;

							assert_eq!(
								State.Agents.Get("agent-shared"),

								Some(json!({ "handle":"agent-shared" })),

								"ChatState.Agents: clone write must be visible through the original handle"
							);

							assert_eq!(State.Agents.Len(), 1);

							assert_eq!(
								State.SessionItems.Len(),

								0,

								"ChatState.SessionItems: registries must be independent actors"
							);

							assert_eq!(State.Sessions.Len(), 0);

							assert_eq!(State.ContextItems.Len(), 0);
						});
					},
				),

				Verify(
					"concurrent-writers-retain-every-update",

					"ChatState::Agents",

					Family,

					|| {
						let State = ChatState::default();

						Run(async move {
							Concurrent(&State.Agents, "ChatState.Agents").await;
						});
					},
				),
			],
		)
	}

	#[cfg(not(feature = "ReactorMainThread"))]
	{
		Unsupported("State::ChatState", "ChatState", "ReactorMainThread")
	}
}
