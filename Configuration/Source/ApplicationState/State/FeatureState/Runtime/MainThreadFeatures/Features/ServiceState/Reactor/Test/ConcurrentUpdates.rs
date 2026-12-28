//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Reactor::Test::ConcurrentUpdates: ConcurrentUpdates

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(4)
		.enable_all()
		.build()
		.expect("tokio runtime");

	// Built outside the runtime so the writers below also race the lazy actor
	// start of every registry as well as each other's writes.
	let State = ServiceState::default();

	Runtime.block_on(async {
		let Registries:Vec<(&str, &Registry)> = vec![
			("PowerSaveBlockers", &State.PowerSaveBlockers),
			("PowerState", &State.PowerState),
			("Tunnels", &State.Tunnels),
			("TunnelProvider", &State.TunnelProvider),
			("PortsAttributesProviders", &State.PortsAttributesProviders),
			("CandidateFilter", &State.CandidateFilter),
			("CandidatePortSource", &State.CandidatePortSource),
			("MCPServers", &State.MCPServers),
			("MCPCollections", &State.MCPCollections),
			("MCPMessages", &State.MCPMessages),
			("MCPState", &State.MCPState),
			("MCPLogs", &State.MCPLogs),
			("SpeechProviders", &State.SpeechProviders),
			("VoiceLiveProviders", &State.VoiceLiveProviders),
			("SpeechEvents", &State.SpeechEvents),
			("TimelineProviders", &State.TimelineProviders),
			("WorkspaceTimelineProviders", &State.WorkspaceTimelineProviders),
			("TimelineEvents", &State.TimelineEvents),
			("LocalizationBundles", &State.LocalizationBundles),
			("Loggers", &State.Loggers),
			("LogEntries", &State.LogEntries),
			("ManagedSocketFactories", &State.ManagedSocketFactories),
			("ManagedSocketEvents", &State.ManagedSocketEvents),
			("CommentControllers", &State.CommentControllers),
			("CommentThreads", &State.CommentThreads),
			("CommentingRanges", &State.CommentingRanges),
			("CommentThreadsViews", &State.CommentThreadsViews),
			("LinkPresentationProviders", &State.LinkPresentationProviders),
			("LinkPresentationWatchers", &State.LinkPresentationWatchers),
			("AutomationRuns", &State.AutomationRuns),
			("AutomationStates", &State.AutomationStates),
			("AutomationProviders", &State.AutomationProviders),
			("ResourceLabelFormatters", &State.ResourceLabelFormatters),
			("CodeMapperProviders", &State.CodeMapperProviders),
			("CodeMapperProgress", &State.CodeMapperProgress),
			("BrowserTabs", &State.BrowserTabs),
			("CDPSessions", &State.CDPSessions),
			("NetworkConnections", &State.NetworkConnections),
			("URIOpeners", &State.URIOpeners),
			("URIOpenAttempts", &State.URIOpenAttempts),
			("ProgressReports", &State.ProgressReports),
			("ShellIntegrations", &State.ShellIntegrations),
			("ShareProviders", &State.ShareProviders),
			("RemoteAgentHosts", &State.RemoteAgentHosts),
			("ProfileContentHandlers", &State.ProfileContentHandlers),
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
			("DebugVisualizerTrees", &State.DebugVisualizerTrees),
			("TaskSystems", &State.TaskSystems),
			("TaskSupportedExecutions", &State.TaskSupportedExecutions),
			("CustomExecutions", &State.CustomExecutions),
			("AuthenticationProviders", &State.AuthenticationProviders),
			("AuthenticationSessions", &State.AuthenticationSessions),
			("DiagnosticCollections", &State.DiagnosticCollections),
			("QuickPickSessions", &State.QuickPickSessions),
			("InputBoxSessions", &State.InputBoxSessions),
			("LanguageStatusItems", &State.LanguageStatusItems),
			("LanguageConfigurations", &State.LanguageConfigurations),
			("TestFollowupProviders", &State.TestFollowupProviders),
			("DebugTrackerFactories", &State.DebugTrackerFactories),
			("QuickDiffProviders", &State.QuickDiffProviders),
			("TerminalQuickFixProviders", &State.TerminalQuickFixProviders),
			("TerminalCompletionProviders", &State.TerminalCompletionProviders),
			("ChatCustomAgentProviders", &State.ChatCustomAgentProviders),
			("ChatInstructionsProviders", &State.ChatInstructionsProviders),
			("ChatSkillProviders", &State.ChatSkillProviders),
			("ChatHookProviders", &State.ChatHookProviders),
			("ChatMappedEditsProviders", &State.ChatMappedEditsProviders),
			("SecretKeys", &State.SecretKeys),
			("FileSearchProviders", &State.FileSearchProviders),
			("TextSearchProviders", &State.TextSearchProviders),
			("CanonicalURIProviders", &State.CanonicalURIProviders),
			(
				"EditSessionIdentityProviders",

				&State.EditSessionIdentityProviders,
			),
			("AITextSearchProviders", &State.AITextSearchProviders),
		];

		// Concurrent inserts into every service-state registry through cloned
		// handles must all survive.
		for (Name, Registry) in &Registries {
			let mut Tasks = Vec::new();

			for Index in 0..8 {
				let Registry = (**Registry).clone();

				Tasks.push(tokio::spawn(async move {
					Registry.Insert(format!("key{Index}"), json!(Index)).await;
				}));
			}

			for Task in Tasks {
				Task.await.expect("writer task");
			}

			assert_eq!(
				Registry.Len(),

				8,

				"{Name}: every concurrent insert must survive"
			);

			for Index in 0..8 {
				assert_eq!(
					Registry.Get(&format!("key{Index}")),

					Some(json!(Index)),

					"{Name}: inserted key must be readable"
				);
			}
		}

		// Concurrent increments through cloned handles must all land; the
		// actor serializes each read-modify-write.
		let First = &State.PowerSaveBlockers;

		First.Insert("shared", json!(0)).await;

		let mut Increments = Vec::new();

		for _ in 0..64 {
			let First = (*First).clone();

			Increments.push(tokio::spawn(async move {
				First.Increment("shared").await
			}));
		}

		let mut Returned = Vec::new();

		for Task in Increments {
			Returned.push(Task.await.expect("increment task"));
		}

		Returned.sort_unstable();

		assert_eq!(Returned, (1..=64).collect::<Vec<u64>>());

		assert_eq!(First.Get("shared"), Some(json!(64)));

		// Concurrent closure-based updates to one object must all be applied.
		First.Insert("counter", json!({ "n":0 })).await;

		let mut Updates = Vec::new();

		for _ in 0..32 {
			let First = (*First).clone();

			Updates.push(tokio::spawn(async move {
				First
					.UpdateEntry("counter", |Object| {
						let Current = Object
							.get("n")
							.and_then(serde_json::Value::as_u64)
							.unwrap_or(0);

						Object.insert("n".to_string(), json!(Current + 1));
					})
					.await
			}));
		}

		for Task in Updates {
			assert!(Task.await.expect("update task"));
		}

		assert_eq!(First.Get("counter"), Some(json!({ "n":32 })));

		// Concurrent appends to one shared array must all survive.
		let mut Appends = Vec::new();

		for Index in 0..32 {
			let First = (*First).clone();

			Appends.push(tokio::spawn(async move {
				First.Append("log", json!(Index)).await;
			}));
		}

		for Task in Appends {
			Task.await.expect("append task");
		}

		assert_eq!(
			First.Get("log").expect("log array").as_array().map(Vec::len),

			Some(32)
		);

		assert_eq!(First.Len(), 11);

		// The last registry stayed untouched by the writes to the first.
		assert_eq!(State.AITextSearchProviders.Len(), 8);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::Registry::Struct as Registry,
	Features::ServiceState::Struct as ServiceState,
};

use serde_json::json;
