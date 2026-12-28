//! # LibraryMountain::IPC::ReactorConformance::State::ServiceState: MainThread service-state reactor checks
//!
//! ## Contract
//!
//! - With `ReactorMainThread`, exercises the
//!   `MainThreadFeatures::Features::ServiceState` aggregate through its real
//!   per-registry and per-counter handles.
//! - Representative registries run the complete CRUD/read/snapshot vocabulary:
//!   `PowerSaveBlockers`, `MCPServers`, `URIOpeners`, `URIOpenAttempts` and
//!   `LogEntries`.
//! - `AllRegistries` walks all 83 service registries and asserts each one is an
//!   independent reactor handle with fresh reads, insert, read-your-writes,
//!   snapshot-sharing clones and remove.
//! - `Counters` walks all 13 service counters and asserts each one starts at 1
//!   and mints contiguous values; `NextBlockerID`, `NextProgressID` and
//!   `NextChatStatusID` have their own surfaces, and concurrent counter mints
//!   on `NextProgressID` are checked too.
//! - Cloned-handle sharing, registry independence and concurrent writers on
//!   `PowerSaveBlockers` are checked too.
//! - Without `ReactorMainThread`, one `Unsupported` check is reported.
//!
//! ## Limits
//!
//! - Expected values encode the documented reactor semantics; the default
//!   mutex/atomic implementation is not compared in process.
//! - The remaining 78 registries are covered by the `AllRegistries` smoke check
//!   rather than the full command vocabulary; they share the same
//!   `Core::Registry::Struct` handle type.

use Reactor::Conformance::Suite;

use super::Unsupported;

/// Builds the `ServiceState` behavioural suite.
pub fn Fn() -> Suite {

	#[cfg(feature = "ReactorMainThread")]
	{
		use std::sync::Arc;

		use serde_json::json;

		use crate::{
			ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
				Core::{
					IDCounter::Struct as IDCounter,
					Registry::Struct as Registry,
				},
				Features::ServiceState::Struct as ServiceState,
			},
			IPC::ReactorConformance::Runtime::Run,
		};

		use super::{
			Check::Fn as Verify,
			MainThreadSupport::{Concurrent, ConcurrentCounter, Counter, Smoke, Vocabulary},
		};

		let Family = "ServiceState";

		Suite::new(
			"State::ServiceState",

			Family,

			vec![
				Verify(
					"power-save-blockers-full-crud-vocabulary",

					"ServiceState::PowerSaveBlockers",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Vocabulary(
								&State.PowerSaveBlockers,

								"ServiceState.PowerSaveBlockers",
							)
							.await;
						});
					},
				),

				Verify(
					"mcp-servers-full-crud-vocabulary",

					"ServiceState::MCPServers",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Vocabulary(
								&State.MCPServers,

								"ServiceState.MCPServers",
							)
							.await;
						});
					},
				),

				Verify(
					"uri-openers-full-crud-vocabulary",

					"ServiceState::URIOpeners",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Vocabulary(
								&State.URIOpeners,

								"ServiceState.URIOpeners",
							)
							.await;
						});
					},
				),

				Verify(
					"uri-open-attempts-full-crud-vocabulary",

					"ServiceState::URIOpenAttempts",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Vocabulary(
								&State.URIOpenAttempts,

								"ServiceState.URIOpenAttempts",
							)
							.await;
						});
					},
				),

				Verify(
					"log-entries-full-crud-vocabulary",

					"ServiceState::LogEntries",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Vocabulary(
								&State.LogEntries,

								"ServiceState.LogEntries",
							)
							.await;
						});
					},
				),

				Verify(
					"all-registries-support-reactor-round-trip",

					"ServiceState::AllRegistries",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							let Registries:Vec<(&str, &Registry)> = vec![
								("PowerSaveBlockers", &State.PowerSaveBlockers),
								("PowerState", &State.PowerState),
								("Tunnels", &State.Tunnels),
								("TunnelProvider", &State.TunnelProvider),
								(
									"PortsAttributesProviders",

									&State.PortsAttributesProviders,
								),
								("CandidateFilter", &State.CandidateFilter),
								(
									"CandidatePortSource",

									&State.CandidatePortSource,
								),
								("MCPServers", &State.MCPServers),
								("MCPCollections", &State.MCPCollections),
								("MCPMessages", &State.MCPMessages),
								("MCPState", &State.MCPState),
								("MCPLogs", &State.MCPLogs),
								("SpeechProviders", &State.SpeechProviders),
								(
									"VoiceLiveProviders",

									&State.VoiceLiveProviders,
								),
								("SpeechEvents", &State.SpeechEvents),
								("TimelineProviders", &State.TimelineProviders),
								(
									"WorkspaceTimelineProviders",

									&State.WorkspaceTimelineProviders,
								),
								("TimelineEvents", &State.TimelineEvents),
								(
									"LocalizationBundles",

									&State.LocalizationBundles,
								),
								("Loggers", &State.Loggers),
								("LogEntries", &State.LogEntries),
								(
									"ManagedSocketFactories",

									&State.ManagedSocketFactories,
								),
								(
									"ManagedSocketEvents",

									&State.ManagedSocketEvents,
								),
								(
									"CommentControllers",

									&State.CommentControllers,
								),
								("CommentThreads", &State.CommentThreads),
								("CommentingRanges", &State.CommentingRanges),
								(
									"CommentThreadsViews",

									&State.CommentThreadsViews,
								),
								(
									"LinkPresentationProviders",

									&State.LinkPresentationProviders,
								),
								(
									"LinkPresentationWatchers",

									&State.LinkPresentationWatchers,
								),
								("AutomationRuns", &State.AutomationRuns),
								("AutomationStates", &State.AutomationStates),
								(
									"AutomationProviders",

									&State.AutomationProviders,
								),
								(
									"ResourceLabelFormatters",

									&State.ResourceLabelFormatters,
								),
								(
									"CodeMapperProviders",

									&State.CodeMapperProviders,
								),
								(
									"CodeMapperProgress",

									&State.CodeMapperProgress,
								),
								("BrowserTabs", &State.BrowserTabs),
								("CDPSessions", &State.CDPSessions),
								(
									"NetworkConnections",

									&State.NetworkConnections,
								),
								("URIOpeners", &State.URIOpeners),
								("URIOpenAttempts", &State.URIOpenAttempts),
								("ProgressReports", &State.ProgressReports),
								("ShellIntegrations", &State.ShellIntegrations),
								("ShareProviders", &State.ShareProviders),
								("RemoteAgentHosts", &State.RemoteAgentHosts),
								(
									"ProfileContentHandlers",

									&State.ProfileContentHandlers,
								),
								("ProfileContent", &State.ProfileContent),
								("WordDefinitions", &State.WordDefinitions),
								(
									"InlineCompletionsUnificationState",

									&State.InlineCompletionsUnificationState,
								),
								(
									"NewSymbolNamesTriggerSupport",

									&State.NewSymbolNamesTriggerSupport,
								),
								("ExtensionLocks", &State.ExtensionLocks),
								("Extensions", &State.Extensions),
								("PerformanceMarks", &State.PerformanceMarks),
								("DocumentEvents", &State.DocumentEvents),
								("DebugSessions", &State.DebugSessions),
								("DebugTypes", &State.DebugTypes),
								("DebugVisualizers", &State.DebugVisualizers),
								(
									"DebugVisualizerTrees",

									&State.DebugVisualizerTrees,
								),
								("TaskSystems", &State.TaskSystems),
								(
									"TaskSupportedExecutions",

									&State.TaskSupportedExecutions,
								),
								("CustomExecutions", &State.CustomExecutions),
								(
									"AuthenticationProviders",

									&State.AuthenticationProviders,
								),
								(
									"AuthenticationSessions",

									&State.AuthenticationSessions,
								),
								(
									"DiagnosticCollections",

									&State.DiagnosticCollections,
								),
								("QuickPickSessions", &State.QuickPickSessions),
								("InputBoxSessions", &State.InputBoxSessions),
								(
									"LanguageStatusItems",

									&State.LanguageStatusItems,
								),
								(
									"LanguageConfigurations",

									&State.LanguageConfigurations,
								),
								(
									"TestFollowupProviders",

									&State.TestFollowupProviders,
								),
								(
									"DebugTrackerFactories",

									&State.DebugTrackerFactories,
								),
								(
									"QuickDiffProviders",

									&State.QuickDiffProviders,
								),
								(
									"TerminalQuickFixProviders",

									&State.TerminalQuickFixProviders,
								),
								(
									"TerminalCompletionProviders",

									&State.TerminalCompletionProviders,
								),
								(
									"ChatCustomAgentProviders",

									&State.ChatCustomAgentProviders,
								),
								(
									"ChatInstructionsProviders",

									&State.ChatInstructionsProviders,
								),
								(
									"ChatSkillProviders",

									&State.ChatSkillProviders,
								),
								("ChatHookProviders", &State.ChatHookProviders),
								(
									"ChatMappedEditsProviders",

									&State.ChatMappedEditsProviders,
								),
								("SecretKeys", &State.SecretKeys),
								(
									"FileSearchProviders",

									&State.FileSearchProviders,
								),
								(
									"TextSearchProviders",

									&State.TextSearchProviders,
								),
								(
									"CanonicalURIProviders",

									&State.CanonicalURIProviders,
								),
								(
									"EditSessionIdentityProviders",

									&State.EditSessionIdentityProviders,
								),
								(
									"AITextSearchProviders",

									&State.AITextSearchProviders,
								),
							];

							Smoke(&Registries, 83, "ServiceState").await;
						});
					},
				),

				Verify(
					"all-counters-mint-contiguously-from-one",

					"ServiceState::Counters",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							let Counters:Vec<(&str, &IDCounter)> = vec![
								("NextBlockerID", &State.NextBlockerID),
								("NextTunnelID", &State.NextTunnelID),
								("NextConnectionID", &State.NextConnectionID),
								("NextBrowserTabID", &State.NextBrowserTabID),
								("NextThreadID", &State.NextThreadID),
								("NextWatcherID", &State.NextWatcherID),
								("NextAutomationID", &State.NextAutomationID),
								(
									"NextDiagnosticCollectionID",

									&State.NextDiagnosticCollectionID,
								),
								("NextProgressID", &State.NextProgressID),
								("NextQuickPickID", &State.NextQuickPickID),
								("NextInputBoxID", &State.NextInputBoxID),
								(
									"NextLanguageStatusID",

									&State.NextLanguageStatusID,
								),
								("NextChatStatusID", &State.NextChatStatusID),
							];

							assert_eq!(
								Counters.len(),

								13,

								"ServiceState: every counter field must be listed"
							);

							for (Name, Counter_) in &Counters {
								Counter(
									Counter_,

									&format!("ServiceState.{Name}"),
								)
								.await;
							}
						});
					},
				),

				Verify(
					"next-blocker-id-mints-contiguously-from-one",

					"ServiceState::NextBlockerID",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Counter(
								&State.NextBlockerID,

								"ServiceState.NextBlockerID",
							)
							.await;
						});
					},
				),

				Verify(
					"next-progress-id-mints-contiguously-from-one",

					"ServiceState::NextProgressID",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Counter(
								&State.NextProgressID,

								"ServiceState.NextProgressID",
							)
							.await;
						});
					},
				),

				Verify(
					"next-chat-status-id-mints-contiguously-from-one",

					"ServiceState::NextChatStatusID",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Counter(
								&State.NextChatStatusID,

								"ServiceState.NextChatStatusID",
							)
							.await;
						});
					},
				),

				Verify(
					"cloned-handles-share-actor-and-registries-stay-independent",

					"ServiceState::PowerSaveBlockers",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							let Blockers = State.PowerSaveBlockers.clone();

							assert!(
								Arc::ptr_eq(
									&Blockers.Snapshot(),

									&State.PowerSaveBlockers.Snapshot(),
								),

								"ServiceState.PowerSaveBlockers: clones must share the latest snapshot"
							);

							Blockers
								.Insert(
									"blocker-shared",

									json!({ "id":"blocker-shared" }),
								)
								.await;

							assert_eq!(
								State.PowerSaveBlockers.Get("blocker-shared"),

								Some(json!({ "id":"blocker-shared" })),

								"ServiceState.PowerSaveBlockers: clone write must be visible through the original handle"
							);

							assert_eq!(State.PowerSaveBlockers.Len(), 1);

							assert_eq!(
								State.AITextSearchProviders.Len(),

								0,

								"ServiceState.AITextSearchProviders: registries must be independent actors"
							);

							assert_eq!(State.MCPServers.Len(), 0);

							assert_eq!(State.LogEntries.Len(), 0);
						});
					},
				),

				Verify(
					"concurrent-writers-retain-every-update",

					"ServiceState::PowerSaveBlockers",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							Concurrent(
								&State.PowerSaveBlockers,

								"ServiceState.PowerSaveBlockers",
							)
							.await;
						});
					},
				),

				Verify(
					"concurrent-counter-mints-are-unique-and-contiguous",

					"ServiceState::NextProgressID",

					Family,

					|| {
						let State = ServiceState::default();

						Run(async move {
							ConcurrentCounter(
								&State.NextProgressID,

								"ServiceState.NextProgressID",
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
		Unsupported("State::ServiceState", "ServiceState", "ReactorMainThread")
	}
}
