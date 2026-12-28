//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Reactor::Test::DefaultOutsideRuntime: DefaultOutsideRuntime

#[test]
fn Fn() {

	// `ServiceState::default()` must be valid outside a Tokio runtime: every
	// registry handle starts with an empty snapshot (and every counter
	// handle at 1), spawning nothing until an async write.
	let State = ServiceState::default();

	assert!(State.PowerSaveBlockers.IsEmpty());

	assert!(State.PowerState.IsEmpty());

	assert!(State.Tunnels.IsEmpty());

	assert!(State.TunnelProvider.IsEmpty());

	assert!(State.PortsAttributesProviders.IsEmpty());

	assert!(State.CandidateFilter.IsEmpty());

	assert!(State.CandidatePortSource.IsEmpty());

	assert!(State.MCPServers.IsEmpty());

	assert!(State.MCPCollections.IsEmpty());

	assert!(State.MCPMessages.IsEmpty());

	assert!(State.MCPState.IsEmpty());

	assert!(State.MCPLogs.IsEmpty());

	assert!(State.SpeechProviders.IsEmpty());

	assert!(State.VoiceLiveProviders.IsEmpty());

	assert!(State.SpeechEvents.IsEmpty());

	assert!(State.TimelineProviders.IsEmpty());

	assert!(State.WorkspaceTimelineProviders.IsEmpty());

	assert!(State.TimelineEvents.IsEmpty());

	assert!(State.LocalizationBundles.IsEmpty());

	assert!(State.Loggers.IsEmpty());

	assert!(State.LogEntries.IsEmpty());

	assert!(State.ManagedSocketFactories.IsEmpty());

	assert!(State.ManagedSocketEvents.IsEmpty());

	assert!(State.CommentControllers.IsEmpty());

	assert!(State.CommentThreads.IsEmpty());

	assert!(State.CommentingRanges.IsEmpty());

	assert!(State.CommentThreadsViews.IsEmpty());

	assert!(State.LinkPresentationProviders.IsEmpty());

	assert!(State.LinkPresentationWatchers.IsEmpty());

	assert!(State.AutomationRuns.IsEmpty());

	assert!(State.AutomationStates.IsEmpty());

	assert!(State.AutomationProviders.IsEmpty());

	assert!(State.ResourceLabelFormatters.IsEmpty());

	assert!(State.CodeMapperProviders.IsEmpty());

	assert!(State.CodeMapperProgress.IsEmpty());

	assert!(State.BrowserTabs.IsEmpty());

	assert!(State.CDPSessions.IsEmpty());

	assert!(State.NetworkConnections.IsEmpty());

	assert!(State.URIOpeners.IsEmpty());

	assert!(State.URIOpenAttempts.IsEmpty());

	assert!(State.ProgressReports.IsEmpty());

	assert!(State.ShellIntegrations.IsEmpty());

	assert!(State.ShareProviders.IsEmpty());

	assert!(State.RemoteAgentHosts.IsEmpty());

	assert!(State.ProfileContentHandlers.IsEmpty());

	assert!(State.ProfileContent.IsEmpty());

	assert!(State.WordDefinitions.IsEmpty());

	assert!(State.InlineCompletionsUnificationState.IsEmpty());

	assert!(State.NewSymbolNamesTriggerSupport.IsEmpty());

	assert!(State.ExtensionLocks.IsEmpty());

	assert!(State.Extensions.IsEmpty());

	assert!(State.PerformanceMarks.IsEmpty());

	assert!(State.DocumentEvents.IsEmpty());

	assert!(State.DebugSessions.IsEmpty());

	assert!(State.DebugTypes.IsEmpty());

	assert!(State.DebugVisualizers.IsEmpty());

	assert!(State.DebugVisualizerTrees.IsEmpty());

	assert!(State.TaskSystems.IsEmpty());

	assert!(State.TaskSupportedExecutions.IsEmpty());

	assert!(State.CustomExecutions.IsEmpty());

	assert!(State.AuthenticationProviders.IsEmpty());

	assert!(State.AuthenticationSessions.IsEmpty());

	assert!(State.DiagnosticCollections.IsEmpty());

	assert!(State.QuickPickSessions.IsEmpty());

	assert!(State.InputBoxSessions.IsEmpty());

	assert!(State.LanguageStatusItems.IsEmpty());

	assert!(State.LanguageConfigurations.IsEmpty());

	assert!(State.TestFollowupProviders.IsEmpty());

	assert!(State.DebugTrackerFactories.IsEmpty());

	assert!(State.QuickDiffProviders.IsEmpty());

	assert!(State.TerminalQuickFixProviders.IsEmpty());

	assert!(State.TerminalCompletionProviders.IsEmpty());

	assert!(State.ChatCustomAgentProviders.IsEmpty());

	assert!(State.ChatInstructionsProviders.IsEmpty());

	assert!(State.ChatSkillProviders.IsEmpty());

	assert!(State.ChatHookProviders.IsEmpty());

	assert!(State.ChatMappedEditsProviders.IsEmpty());

	assert!(State.SecretKeys.IsEmpty());

	assert!(State.FileSearchProviders.IsEmpty());

	assert!(State.TextSearchProviders.IsEmpty());

	assert!(State.CanonicalURIProviders.IsEmpty());

	assert!(State.EditSessionIdentityProviders.IsEmpty());

	assert!(State.AITextSearchProviders.IsEmpty());

	assert_eq!(State.NextBlockerID.Peek(), 1);

	assert_eq!(State.NextTunnelID.Peek(), 1);

	assert_eq!(State.NextConnectionID.Peek(), 1);

	assert_eq!(State.NextBrowserTabID.Peek(), 1);

	assert_eq!(State.NextThreadID.Peek(), 1);

	assert_eq!(State.NextWatcherID.Peek(), 1);

	assert_eq!(State.NextAutomationID.Peek(), 1);

	assert_eq!(State.NextDiagnosticCollectionID.Peek(), 1);

	assert_eq!(State.NextProgressID.Peek(), 1);

	assert_eq!(State.NextQuickPickID.Peek(), 1);

	assert_eq!(State.NextInputBoxID.Peek(), 1);

	assert_eq!(State.NextLanguageStatusID.Peek(), 1);

	assert_eq!(State.NextChatStatusID.Peek(), 1);

	let Aggregate = MainThreadState::default();

	assert!(Aggregate.Services.PowerSaveBlockers.IsEmpty());

	assert!(Aggregate.Services.AITextSearchProviders.IsEmpty());

	assert_eq!(Aggregate.Services.NextBlockerID.Peek(), 1);
}

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::{
	Core::State::Struct as MainThreadState,
	Features::ServiceState::Struct as ServiceState,
};
