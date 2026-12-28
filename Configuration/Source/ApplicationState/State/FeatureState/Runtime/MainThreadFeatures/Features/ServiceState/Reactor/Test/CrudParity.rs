//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Reactor::Test::CrudParity: CrudParity

#[test]
fn Fn() {

	let Runtime = tokio::runtime::Builder::new_multi_thread()
		.worker_threads(2)
		.enable_all()
		.build()
		.expect("tokio runtime");

	Runtime.block_on(async {
		let State = ServiceState::default();

		// Every service-state registry is an independent reactor actor; run the
		// full command vocabulary against each one so no field was left on the
		// synchronous mutex implementation.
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

		assert_eq!(
			Registries.len(),

			83,

			"every service-state registry must be covered"
		);

		for (Name, Registry) in &Registries {
			// Fresh reads.
			assert!(Registry.IsEmpty(), "{Name}: fresh registry must be empty");

			assert_eq!(Registry.Len(), 0, "{Name}: fresh length");

			assert_eq!(Registry.Get("missing"), None, "{Name}: missing key");

			assert!(!Registry.Contains("missing"), "{Name}: missing contains");

			assert!(Registry.Keys().is_empty(), "{Name}: fresh keys");

			assert!(Registry.Values().is_empty(), "{Name}: fresh values");

			// Insert, replace and read-your-writes.
			assert_eq!(
				Registry.Insert("k1", json!({ "n":1 })).await,

				None,

				"{Name}: first insert"
			);

			assert!(Registry.Contains("k1"), "{Name}: contains after insert");

			assert_eq!(Registry.Len(), 1, "{Name}: length after insert");

			assert_eq!(
				Registry.Get("k1"),

				Some(json!({ "n":1 })),

				"{Name}: read after insert"
			);

			assert_eq!(
				Registry.Insert("k1", json!({ "n":2 })).await,

				Some(json!({ "n":1 })),

				"{Name}: replace returns the replaced value"
			);

			assert_eq!(
				Registry.Get("k1"),

				Some(json!({ "n":2 })),

				"{Name}: read after replace"
			);

			// Update closure.
			assert!(
				Registry
					.Update("k1", |Entry| {
						Entry["n"] = json!(5);
					})
					.await,

				"{Name}: update existing"
			);

			assert!(
				!Registry.Update("missing", |_| {}).await,

				"{Name}: update missing"
			);

			assert_eq!(
				Registry.Get("k1"),

				Some(json!({ "n":5 })),

				"{Name}: update result"
			);

			// UpdateEntry closure and scalar coercion.
			assert!(
				Registry
					.UpdateEntry("k1", |Entry| {
						Entry.insert("flag".to_string(), json!(true));
					})
					.await,

				"{Name}: update entry existing"
			);

			assert!(
				!Registry.UpdateEntry("missing", |_| {}).await,

				"{Name}: update entry missing"
			);

			assert_eq!(
				Registry.Get("k1"),

				Some(json!({ "n":5, "flag":true })),

				"{Name}: update entry result"
			);

			Registry.Insert("scalar", json!(7)).await;

			assert!(
				Registry
					.UpdateEntry("scalar", |Entry| {
						Entry.insert("x".to_string(), json!(1));
					})
					.await,

				"{Name}: update entry coerces scalar"
			);

			assert_eq!(
				Registry.Get("scalar"),

				Some(json!({ "x":1 })),

				"{Name}: coerced entry"
			);

			// Merge inserts missing keys and shallow-merges objects.
			assert_eq!(
				Registry.Merge("k1", json!({ "extra":4 })).await,

				Some(json!({ "n":5, "flag":true, "extra":4 })),

				"{Name}: merge existing"
			);

			assert_eq!(
				Registry.Merge("fresh", json!({ "k":1 })).await,

				Some(json!({ "k":1 })),

				"{Name}: merge missing"
			);

			assert_eq!(
				Registry.Get("fresh"),

				Some(json!({ "k":1 })),

				"{Name}: merge read"
			);

			// Append / AppendField / SetField.
			Registry.Append("list", json!(1)).await;

			Registry.Append("list", json!(2)).await;

			Registry.Append("scalar2", json!("x")).await;

			assert_eq!(
				Registry.Get("list"),

				Some(json!([1, 2])),

				"{Name}: append array"
			);

			assert_eq!(
				Registry.Get("scalar2"),

				Some(json!(["x"])),

				"{Name}: append coerces scalar"
			);

			Registry.AppendField("object", "items", json!("a")).await;

			Registry.AppendField("object", "items", json!("b")).await;

			assert_eq!(
				Registry.Get("object"),

				Some(json!({ "items":["a", "b"] })),

				"{Name}: append field"
			);

			assert!(
				Registry.SetField("object", "name", json!("named")).await,

				"{Name}: set field existing"
			);

			assert!(
				!Registry.SetField("missing", "name", json!("none")).await,

				"{Name}: set field missing"
			);

			assert_eq!(
				Registry.Get("object"),

				Some(json!({ "items":["a", "b"], "name":"named" })),

				"{Name}: set field result"
			);

			// Increment.
			assert_eq!(
				Registry.Increment("count").await,

				1,

				"{Name}: first increment"
			);

			assert_eq!(
				Registry.Increment("count").await,

				2,

				"{Name}: second increment"
			);

			assert_eq!(
				Registry.Get("count"),

				Some(json!(2)),

				"{Name}: increment read"
			);

			// Sorted keys, values and the shared snapshot.
			assert_eq!(
				Registry.Keys(),

				vec![
					"count".to_string(),

					"fresh".to_string(),

					"k1".to_string(),

					"list".to_string(),

					"object".to_string(),

					"scalar".to_string(),

					"scalar2".to_string(),
				],

				"{Name}: keys sorted"
			);

			assert_eq!(Registry.Values().len(), 7, "{Name}: values length");

			assert_eq!(Registry.Snapshot().len(), 7, "{Name}: snapshot length");

			assert_eq!(
				Registry.Read(|Map| Map.len()),

				7,

				"{Name}: borrowed read length"
			);

			// Remove returns the removed value; a second remove is None.
			assert_eq!(
				Registry.Remove("k1").await,

				Some(json!({ "n":5, "flag":true, "extra":4 })),

				"{Name}: remove existing"
			);

			assert_eq!(
				Registry.Remove("k1").await,

				None,

				"{Name}: remove missing"
			);

			assert_eq!(Registry.Get("k1"), None, "{Name}: read after remove");

			// Clear.
			Registry.Clear().await;

			assert!(Registry.IsEmpty(), "{Name}: clear empties");

			assert_eq!(Registry.Len(), 0, "{Name}: length after clear");
		}

		// Cloned handles share the same actor and latest snapshot.
		let First = State.PowerSaveBlockers.clone();

		assert!(std::sync::Arc::ptr_eq(
			&First.Snapshot(),

			&State.PowerSaveBlockers.Snapshot()
		));

		First.Insert("shared", json!({ "handle":"shared" })).await;

		assert_eq!(
			State.PowerSaveBlockers.Get("shared"),

			Some(json!({ "handle":"shared" })),

			"clone write must be visible through the original handle"
		);

		assert_eq!(State.PowerSaveBlockers.Len(), 1);

		assert_eq!(
			State.AITextSearchProviders.Len(),

			0,

			"registries must be independent actors"
		);
	});
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::Registry::Struct as Registry,
	Features::ServiceState::Struct as ServiceState,
};

use serde_json::json;
