//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::ImplDefault: ImplDefault

impl Default for Struct {

	fn default() -> Self {
		Self {
			AutomationProviders:Registry::new(),

			AutomationRuns:Registry::new(),

			AutomationStates:Registry::new(),

			BrowserTabs:Registry::new(),

			CDPSessions:Registry::new(),

			CandidateFilter:Registry::new(),

			CandidatePortSource:Registry::new(),

			CodeMapperProviders:Registry::new(),

			CodeMapperProgress:Registry::new(),

			DebugSessions:Registry::new(),

			DebugTypes:Registry::new(),

			DebugVisualizerTrees:Registry::new(),

			DebugVisualizers:Registry::new(),

			CustomExecutions:Registry::new(),

			DocumentEvents:Registry::new(),

			CommentControllers:Registry::new(),

			CommentThreads:Registry::new(),

			CommentThreadsViews:Registry::new(),

			CommentingRanges:Registry::new(),

			ExtensionLocks:Registry::new(),

			Extensions:Registry::new(),

			LinkPresentationProviders:Registry::new(),

			LinkPresentationWatchers:Registry::new(),

			LocalizationBundles:Registry::new(),

			LogEntries:Registry::new(),

			Loggers:Registry::new(),

			ManagedSocketEvents:Registry::new(),

			ManagedSocketFactories:Registry::new(),

			MCPCollections:Registry::new(),

			MCPLogs:Registry::new(),

			MCPMessages:Registry::new(),

			MCPServers:Registry::new(),

			MCPState:Registry::new(),

			NetworkConnections:Registry::new(),

			NextAutomationID:IDCounter::new(1),

			NextBlockerID:IDCounter::new(1),

			NextBrowserTabID:IDCounter::new(1),

			NextChatStatusID:IDCounter::new(1),

			NextConnectionID:IDCounter::new(1),

			NextDiagnosticCollectionID:IDCounter::new(1),

			NextProgressID:IDCounter::new(1),

			NextInputBoxID:IDCounter::new(1),

			NextLanguageStatusID:IDCounter::new(1),

			NextQuickPickID:IDCounter::new(1),

			NextThreadID:IDCounter::new(1),

			NextTunnelID:IDCounter::new(1),

			NextWatcherID:IDCounter::new(1),

			PerformanceMarks:Registry::new(),

			PortsAttributesProviders:Registry::new(),

			PowerSaveBlockers:Registry::new(),

			PowerState:Registry::new(),

			ProfileContent:Registry::new(),

			ProfileContentHandlers:Registry::new(),

			WordDefinitions:Registry::new(),

			InlineCompletionsUnificationState:Registry::new(),

			NewSymbolNamesTriggerSupport:Registry::new(),

			RemoteAgentHosts:Registry::new(),

			ResourceLabelFormatters:Registry::new(),

			ShareProviders:Registry::new(),

			SpeechEvents:Registry::new(),

			SpeechProviders:Registry::new(),

			TaskSupportedExecutions:Registry::new(),

			TaskSystems:Registry::new(),

			TimelineEvents:Registry::new(),

			TimelineProviders:Registry::new(),

			Tunnels:Registry::new(),

			TunnelProvider:Registry::new(),

			URIOpeners:Registry::new(),

			URIOpenAttempts:Registry::new(),

			ProgressReports:Registry::new(),

			ShellIntegrations:Registry::new(),

			VoiceLiveProviders:Registry::new(),

			WorkspaceTimelineProviders:Registry::new(),

			AuthenticationProviders:Registry::new(),

			AuthenticationSessions:Registry::new(),

			ChatCustomAgentProviders:Registry::new(),

			ChatHookProviders:Registry::new(),

			ChatInstructionsProviders:Registry::new(),

			ChatMappedEditsProviders:Registry::new(),

			ChatSkillProviders:Registry::new(),

			DebugTrackerFactories:Registry::new(),

			DiagnosticCollections:Registry::new(),

			InputBoxSessions:Registry::new(),

			LanguageConfigurations:Registry::new(),

			LanguageStatusItems:Registry::new(),

			QuickDiffProviders:Registry::new(),

			QuickPickSessions:Registry::new(),

			TerminalCompletionProviders:Registry::new(),

			TerminalQuickFixProviders:Registry::new(),

			TestFollowupProviders:Registry::new(),

			SecretKeys:Registry::new(),

			FileSearchProviders:Registry::new(),

			TextSearchProviders:Registry::new(),

			CanonicalURIProviders:Registry::new(),

			EditSessionIdentityProviders:Registry::new(),

			AITextSearchProviders:Registry::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

use std::collections::BTreeMap;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::Struct as Registry;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::Struct as IDCounter;
