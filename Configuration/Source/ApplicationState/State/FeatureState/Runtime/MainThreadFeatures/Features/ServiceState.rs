//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState: ServiceState

/// Power, tunnel, MCP, speech, timeline, localization, logging, sockets,
/// comments, automation, progress and shell-integration registries.
pub struct FeaturesServiceState {
	/// Power-save-blocker id -> `{ id, type }`.
	pub PowerSaveBlockers: Registry,

	/// Last observed OS power snapshot (`"current"` -> `{ battery, locked,
	/// thermal, observedAt }`) used by the power monitor to detect changes.
	pub PowerState: Registry,

	/// Tunnel remote address -> tunnel descriptor.
	pub Tunnels: Registry,

	/// Tunnel-provider feature payload.
	pub TunnelProvider: Registry,

	/// Ports-attributes provider handle -> registration.
	pub PortsAttributesProviders: Registry,

	/// Candidate filter setting.
	pub CandidateFilter: Registry,

	/// Candidate port source setting.
	pub CandidatePortSource: Registry,

	/// MCP server id -> server definition.
	pub MCPServers: Registry,

	/// MCP collection id -> `{ id, servers }`.
	pub MCPCollections: Registry,

	/// MCP server id -> array of received messages.
	pub MCPMessages: Registry,

	/// MCP server id -> connection state.
	pub MCPState: Registry,

	/// MCP server id -> array of published log entries.
	pub MCPLogs: Registry,

	/// Speech-provider handle -> registration.
	pub SpeechProviders: Registry,

	/// Voice-live-provider handle -> registration.
	pub VoiceLiveProviders: Registry,

	/// Speech session id -> array of events.
	pub SpeechEvents: Registry,

	/// Timeline provider id -> registration.
	pub TimelineProviders: Registry,

	/// Workspace timeline provider id -> registration.
	pub WorkspaceTimelineProviders: Registry,

	/// Timeline provider id -> array of change events.
	pub TimelineEvents: Registry,

	/// Bundle key (`extension/language`) -> bundle contents.
	pub LocalizationBundles: Registry,

	/// Logger resource -> logger registration.
	pub Loggers: Registry,

	/// Logger resource -> array of log entries.
	pub LogEntries: Registry,

	/// Managed socket factory id -> registration.
	pub ManagedSocketFactories: Registry,

	/// Managed socket id -> array of lifecycle events.
	pub ManagedSocketEvents: Registry,

	/// Comment controller id -> registration.
	pub CommentControllers: Registry,

	/// Comment thread id -> thread snapshot.
	pub CommentThreads: Registry,

	/// Comment controller id -> commenting ranges.
	pub CommentingRanges: Registry,

	/// Comment-threads-view id -> registration.
	pub CommentThreadsViews: Registry,

	/// Link-presentation provider id -> registration.
	pub LinkPresentationProviders: Registry,

	/// Link-presentation watcher id -> registration.
	pub LinkPresentationWatchers: Registry,

	/// Automation run id -> `{ handle, state }`.
	pub AutomationRuns: Registry,

	/// Automation handle -> state document.
	pub AutomationStates: Registry,

	/// Automation provider handle -> registration.
	pub AutomationProviders: Registry,

	/// Resource-label formatter key -> registration.
	pub ResourceLabelFormatters: Registry,

	/// Code-mapper provider handle -> registration.
	pub CodeMapperProviders: Registry,

	/// Code-mapper request id -> array of streamed edit progress entries.
	pub CodeMapperProgress: Registry,

	/// Browser-tab id -> tab descriptor.
	pub BrowserTabs: Registry,

	/// CDP session id -> session descriptor.
	pub CDPSessions: Registry,

	/// Network connection id -> connection descriptor.
	pub NetworkConnections: Registry,

	/// URI-opener id -> registration.
	pub URIOpeners: Registry,

	/// URI string -> last external-open attempt
	/// (`{ uri, scheme, state, candidates, evaluated, chosen,
	/// targetUri, error, at }`). State machine:
	/// `CandidateListed -> CanOpenEvaluated -> Opened` / `OpenFailed`; opener
	/// entries in `URIOpeners` carry `state: "Registered"`.
	pub URIOpenAttempts: Registry,

	/// Progress handle -> `{ handle, location, options, lastReport }`
	/// (MainThread UI progress reports owned by `OrphanProvider`).
	pub ProgressReports: Registry,

	/// Terminal id -> `{ providerHandle, sideCarIdentifier, terminalId }`
	/// (shell-integration registrations owned by `OrphanProvider`).
	pub ShellIntegrations: Registry,

	/// Share provider id -> registration.
	pub ShareProviders: Registry,

	/// Remote agent host id -> registration.
	pub RemoteAgentHosts: Registry,

	/// Profile-content handler id -> registration.
	pub ProfileContentHandlers: Registry,

	/// Profile-content id -> stored profile document.
	pub ProfileContent: Registry,

	/// Language-feature word definitions (`"current"` -> last accepted list).
	pub WordDefinitions: Registry,

	/// Inline-completions unification state (`"current"` -> last accepted
	/// state).
	pub InlineCompletionsUnificationState: Registry,

	/// New-symbol-names provider handle -> last
	/// `$supportsAutomaticNewSymbolNamesTriggerKind` answer.
	pub NewSymbolNamesTriggerSupport: Registry,

	/// Extension lock id -> `{ id, owner, held }`.
	pub ExtensionLocks: Registry,

	/// Extension id -> activation record.
	pub Extensions: Registry,

	/// Performance mark name -> payload.
	pub PerformanceMarks: Registry,

	/// Custom-editor/document event channel -> array of events.
	pub DocumentEvents: Registry,

	/// Debug session id -> `{ name, cached, ... }` (MainThread debug service).
	pub DebugSessions: Registry,

	/// Registered debug types (`"types"` -> array of type names).
	pub DebugTypes: Registry,

	/// Debug visualizer `extensionId/id` -> registration.
	pub DebugVisualizers: Registry,

	/// Debug visualizer tree key -> registration.
	pub DebugVisualizerTrees: Registry,

	/// Registered task systems keyed by scheme.
	pub TaskSystems: Registry,

	/// Supported task execution kinds (`"flags"` -> payload).
	pub TaskSupportedExecutions: Registry,

	/// Custom task execution id -> completion result.
	pub CustomExecutions: Registry,

	/// Monotonic power-blocker id counter.
	pub NextBlockerID: IDCounter,

	/// Monotonic tunnel id counter.
	pub NextTunnelID: IDCounter,

	/// Monotonic network-connection id counter.
	pub NextConnectionID: IDCounter,

	/// Monotonic browser-tab id counter.
	pub NextBrowserTabID: IDCounter,

	/// Monotonic comment-thread id counter.
	pub NextThreadID: IDCounter,

	/// Monotonic link-presentation watcher id counter.
	pub NextWatcherID: IDCounter,

	/// Monotonic automation run id counter.
	pub NextAutomationID: IDCounter,

	/// Authentication provider id -> `{ providerId, label, handle, sidecar,
	/// options }`.
	pub AuthenticationProviders: Registry,

	/// `providerId/sessionId` -> authentication session DTO.
	pub AuthenticationSessions: Registry,

	/// Diagnostic collection handle -> `{ handle, name }`.
	pub DiagnosticCollections: Registry,

	/// Quick-pick controller session id -> session snapshot.
	pub QuickPickSessions: Registry,

	/// Input-box controller session id -> session snapshot.
	pub InputBoxSessions: Registry,

	/// Language status item handle -> language status item DTO.
	pub LanguageStatusItems: Registry,

	/// Language id -> language configuration DTO.
	pub LanguageConfigurations: Registry,

	/// Test follow-up provider handle -> `{ handle, sidecar }`.
	pub TestFollowupProviders: Registry,

	/// Debug adapter tracker factory key -> `{ debugType, handle, sidecar }`.
	pub DebugTrackerFactories: Registry,

	/// Terminal quick-fix provider handle -> `{ handle, sidecar }`.
	pub TerminalQuickFixProviders: Registry,

	/// Terminal completion provider handle -> `{ handle, sidecar }`.
	pub TerminalCompletionProviders: Registry,

	/// Chat custom-agent provider id -> `{ providerId, handle, sidecar }`.
	pub ChatCustomAgentProviders: Registry,

	/// Chat instructions provider id -> `{ providerId, handle, sidecar }`.
	pub ChatInstructionsProviders: Registry,

	/// Chat skill provider id -> `{ providerId, handle, sidecar }`.
	pub ChatSkillProviders: Registry,

	/// Chat hook provider id -> `{ providerId, handle, sidecar }`.
	pub ChatHookProviders: Registry,

	/// Chat mapped-edits provider key -> `{ handle, sidecar, selector }`.
	pub ChatMappedEditsProviders: Registry,

	/// Monotonic diagnostic-collection handle counter.
	pub NextDiagnosticCollectionID: IDCounter,

	/// Monotonic progress-report handle counter.
	pub NextProgressID: IDCounter,

	/// Monotonic quick-pick session id counter.
	pub NextQuickPickID: IDCounter,

	/// Monotonic input-box session id counter.
	pub NextInputBoxID: IDCounter,

	/// Monotonic language status item handle counter.
	pub NextLanguageStatusID: IDCounter,

	/// Monotonic chat status item handle counter.
	pub NextChatStatusID: IDCounter,

	/// Extension identifier -> array of secret key names stored in this
	/// session (the OS keyring exposes no key enumeration API).
	pub SecretKeys: Registry,

	/// File-search provider scheme -> `{ scheme, handle, sidecar }`.
	pub FileSearchProviders: Registry,

	/// Text-search provider scheme -> `{ scheme, handle, sidecar }`.
	pub TextSearchProviders: Registry,

	/// Canonical-URI provider scheme -> `{ scheme, handle, sidecar }`.
	pub CanonicalURIProviders: Registry,

	/// Edit-session identity provider scheme -> `{ scheme, handle, sidecar }`.
	pub EditSessionIdentityProviders: Registry,

	/// AI text-search provider handle -> `{ handle, sidecar }`.
	pub AITextSearchProviders: Registry,

	/// Typed provider-registration broker: one owner per service provider key
	/// (comments, terminal providers, chat custom providers, test follow-ups).
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod ImplDefault;

/// Service-state reactor tests (only compiled under `ReactorMainThread`).
#[cfg(feature = "ReactorMainThread")]
pub mod Reactor;

use std::sync::atomic::AtomicU64;

use std::sync::atomic::Ordering as AtomicOrdering;

use parking_lot::Mutex;

use serde_json::Value;

use serde_json::json;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Registry::CoreRegistryRowType as Registry;

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::IDCounter::CoreIDCounterRow as IDCounter;
