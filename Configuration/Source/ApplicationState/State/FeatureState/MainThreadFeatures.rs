//! # LibraryMountain::ApplicationState::State::FeatureState::MainThreadFeatures: in-memory MainThread feature registries
//!
//! ## Contract
//!
//! - `Registry`: mutex-guarded `BTreeMap<String, Value>` with `Insert`, `Get`,
//!   `Remove`, `Contains`, `Keys`, `Values`, `Len`, `IsEmpty`, `Update`,
//!   `UpdateEntry`, `Merge`, `Append`, `AppendField`, `SetField`,
//!   `Increment`, `Clear` and `Take` operations; every read clones the stored
//!   value so no lock is held across an effect `.await`.
//! - `IdCounter`: relaxed atomic counter with `Next` and `Peek`.
//! - `State`: aggregates the MainThread feature registries into six groups -
//!   `Testing`, `Notebooks`, `Chat`, `LanguageModels`, `Editors` and
//!   `Services` - so the `MainThread*` effect families keep real state instead
//!   of returning typed defaults.
//! - `ServiceState.UriOpeners` is the unified external-URI-opener registry
//!   keyed by opener id (multiple openers per scheme; entries carry
//!   `kind: "externalUriOpener"`, `schemes`, `extensionId`, `label`,
//!   `options`, `priority` and `state: "Registered"`).
//!   `ServiceState.UriOpenAttempts` holds the latest open attempt per URI
//!   (`CandidateListed -> CanOpenEvaluated -> Opened` / `OpenFailed`).
//! - `MUST` start every id counter at 1 in `Default`.
//! - Refuses an unknown key: `Get`/`Remove`/`Update` return `None`/`false`
//!   (mechanism: `Option`/`bool`).
//!
//! ## Limits
//!
//! - State is process-local and in-memory; nothing here is persisted across
//!   restarts.
//! - Values are opaque JSON. The effect families own the field vocabulary and
//!   validate shapes; the registry never inspects entries.
//! - Completed test runs are pruned to the most recent `MaxFinishedRuns`
//!   entries by `TestingState::RetainFinishedRuns` (their outputs, coverage and
//!   messages are removed with them); callers invoke it after a run reaches a
//!   terminal status.
//! - Disposed kernels are removed together with their messages and source
//!   actions by `MainThreadNotebooks::removeKernel`, which also drops cell and
//!   notebook executions whose `controllerId` matches the removed kernel.
//! - Closed notebook documents are evicted by
//!   `MainThreadNotebooks::CloseNotebook` (Sky's `sky:notebook:closed` IPC
//!   arm), which removes the document, its editors and its executions.
//!   `NotebookProvider::OnDidCloseNotebookDocument` remains bookkeeping only.

use std::{
	collections::BTreeMap,
	sync::atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use parking_lot::Mutex;
use serde_json::{Value, json};

/// In-memory key/value registry for one MainThread feature family.
#[derive(Default)]
pub struct Registry {
	/// Entries keyed by a string identifier; values are opaque JSON.
	Entries:Mutex<BTreeMap<String, Value>>,
}

impl Registry {
	/// Creates an empty registry.
	pub fn new() -> Self { Self::default() }

	/// Stores `Entry` under `Key`, returning the replaced value.
	pub fn Insert(&self, Key:impl Into<String>, Entry:Value) -> Option<Value> {
		self.Entries.lock().insert(Key.into(), Entry)
	}

	/// Returns a clone of the value stored under `Key`.
	pub fn Get(&self, Key:&str) -> Option<Value> {
		self.Entries.lock().get(Key).cloned()
	}

	/// Removes and returns the value stored under `Key`.
	pub fn Remove(&self, Key:&str) -> Option<Value> {
		self.Entries.lock().remove(Key)
	}

	/// Returns `true` when `Key` is present.
	pub fn Contains(&self, Key:&str) -> bool {
		self.Entries.lock().contains_key(Key)
	}

	/// Returns every stored key in sorted order.
	pub fn Keys(&self) -> Vec<String> {
		self.Entries.lock().keys().cloned().collect()
	}

	/// Returns clones of every stored value in key order.
	pub fn Values(&self) -> Vec<Value> {
		self.Entries.lock().values().cloned().collect()
	}

	/// Returns the number of stored entries.
	pub fn Len(&self) -> usize { self.Entries.lock().len() }

	/// Returns `true` when the registry has no entries.
	pub fn IsEmpty(&self) -> bool { self.Entries.lock().is_empty() }

	/// Applies `Change` to the value stored under `Key`; `false` when absent.
	pub fn Update<F>(&self, Key:&str, Change:F) -> bool
	where
		F:FnOnce(&mut Value),
	{
		let mut Guard = self.Entries.lock();

		match Guard.get_mut(Key) {
			Some(Entry) => {
				Change(Entry);

				true
			},

			None => false,
		}
	}

	/// Applies `Change` to the object stored under `Key`, coercing a missing
	/// or non-object entry to an empty object first; `false` when absent.
	pub fn UpdateEntry<F>(&self, Key:&str, Change:F) -> bool
	where
		F:FnOnce(&mut serde_json::Map<String, Value>),
	{
		let mut Guard = self.Entries.lock();

		match Guard.get_mut(Key) {
			Some(Entry) => {
				if !Entry.is_object() {
					*Entry = json!({});
				}

				match Entry.as_object_mut() {
					Some(Object) => {
						Change(Object);

						true
					},

					None => false,
				}
			},

			None => false,
		}
	}

	/// Inserts `Patch` when `Key` is absent; otherwise shallow-merges object
	/// fields into an object entry (or replaces a non-object entry).
	pub fn Merge(&self, Key:impl Into<String>, Patch:Value) -> Option<Value> {
		let Key = Key.into();

		let mut Guard = self.Entries.lock();

		match Guard.get_mut(&Key) {
			Some(Existing) => {
				if Existing.is_object() && Patch.is_object() {
					if let (Some(Target), Some(Source)) =
						(Existing.as_object_mut(), Patch.as_object())
					{
						for (Name, Value_) in Source {
							Target.insert(Name.clone(), Value_.clone());
						}
					}
				} else {
					*Existing = Patch;
				}

				Some(Existing.clone())
			},

			None => {
				Guard.insert(Key, Patch.clone());

				Some(Patch)
			},
		}
	}

	/// Appends `Item` to the array stored under `Key`, creating the array when
	/// missing or non-array.
	pub fn Append(&self, Key:impl Into<String>, Item:Value) {
		let mut Guard = self.Entries.lock();

		let Slot = Guard
			.entry(Key.into())
			.or_insert_with(|| Value::Array(Vec::new()));

		if !Slot.is_array() {
			*Slot = Value::Array(Vec::new());
		}

		if let Some(Array) = Slot.as_array_mut() {
			Array.push(Item);
		}
	}

	/// Appends `Item` to the array field `Field` of the object stored under
	/// `Key`, creating the entry, object and array as needed.
	pub fn AppendField(&self, Key:&str, Field:&str, Item:Value) {
		let mut Guard = self.Entries.lock();

		let Entry = Guard.entry(Key.to_string()).or_insert_with(|| json!({}));

		if !Entry.is_object() {
			*Entry = json!({});
		}

		if let Some(Object) = Entry.as_object_mut() {
			let Slot = Object
				.entry(Field.to_string())
				.or_insert_with(|| Value::Array(Vec::new()));

			if !Slot.is_array() {
				*Slot = Value::Array(Vec::new());
			}

			if let Some(Array) = Slot.as_array_mut() {
				Array.push(Item);
			}
		}
	}

	/// Sets the field `Field` of the object stored under `Key`; `false` when
	/// `Key` is absent.
	pub fn SetField(&self, Key:&str, Field:&str, FieldValue:Value) -> bool {
		self.UpdateEntry(Key, |Object| {
			Object.insert(Field.to_string(), FieldValue);
		})
	}

	/// Increments the numeric value stored under `Key` by one (starting at
	/// zero when missing or non-numeric) and returns the new value.
	pub fn Increment(&self, Key:impl Into<String>) -> u64 {
		let mut Guard = self.Entries.lock();

		let Entry = Guard.entry(Key.into()).or_insert_with(|| json!(0));

		let Current = Entry.as_u64().unwrap_or(0).saturating_add(1);

		*Entry = json!(Current);

		Current
	}

	/// Removes every entry.
	pub fn Clear(&self) { self.Entries.lock().clear(); }
}

/// Relaxed monotonic counter for minting identifiers.
#[derive(Default)]
pub struct IdCounter {
	/// Current counter value.
	Value:AtomicU64,
}

impl IdCounter {
	/// Creates a counter starting at `Start`.
	pub fn new(Start:u64) -> Self { Self { Value:AtomicU64::new(Start) } }

	/// Returns the current value and increments the counter.
	pub fn Next(&self) -> u64 {
		self.Value.fetch_add(1, AtomicOrdering::Relaxed)
	}

	/// Returns the current value without incrementing.
	pub fn Peek(&self) -> u64 { self.Value.load(AtomicOrdering::Relaxed) }
}

/// Testing registries: controllers, item tree, runs, profiles and run payloads.
pub struct TestingState {
	/// Controller id -> `{ label, capabilities, ... }`.
	pub Controllers:Registry,

	/// Test id -> test item snapshot.
	pub Items:Registry,

	/// Run id -> `{ controllerId, profileId, status, results, tasks, ... }`.
	pub Runs:Registry,

	/// `controllerId/profileId` -> published run profile.
	pub Profiles:Registry,

	/// `controllerId/profileId` -> run configuration.
	pub RunConfigs:Registry,

	/// Run id -> array of output entries.
	pub Outputs:Registry,

	/// Run id -> array of coverage entries.
	pub Coverage:Registry,

	/// Run id -> array of test messages.
	pub Messages:Registry,

	/// Controller id -> array of test diff operations.
	pub Diffs:Registry,

	/// Test id -> retirement marker.
	pub Retired:Registry,

	/// Diff-subscription state (`"active"` -> boolean).
	pub DiffSubscribers:Registry,

	/// Monotonic test-run id counter.
	pub NextRunID:IdCounter,
}

impl Default for TestingState {
	fn default() -> Self {
		Self {
			Controllers:Registry::new(),

			Coverage:Registry::new(),

			Diffs:Registry::new(),

			DiffSubscribers:Registry::new(),

			Items:Registry::new(),

			Messages:Registry::new(),

			NextRunID:IdCounter::new(1),

			Outputs:Registry::new(),

			Profiles:Registry::new(),

			Retired:Registry::new(),

			RunConfigs:Registry::new(),

			Runs:Registry::new(),
		}
	}
}

/// Maximum number of finished test runs retained in `TestingState.Runs`.
pub const MaxFinishedRuns:usize = 64;

impl TestingState {
	/// Prunes the oldest finished test runs so at most `MaxFinishedRuns`
	/// remain, removing each pruned run's outputs, coverage and messages too.
	///
	/// A run is finished when it carries `finishedAt` or a terminal `status`
	/// (`passed`, `failed`, `skipped` or `errored`). Active runs are never
	/// touched.
	pub fn RetainFinishedRuns(&self) {
		let mut Finished:Vec<(u64, String)> = self
			.Runs
			.Keys()
			.into_iter()
			.filter_map(|Key| {
				let Run = self.Runs.Get(&Key)?;

				let Status = Run
					.get("status")
					.and_then(Value::as_str)
					.unwrap_or("");

				let Done = Run.get("finishedAt").is_some()
					|| matches!(
						Status,
						"passed" | "failed" | "skipped" | "errored"
					);

				if !Done {
					return None;
				}

				let Order = Key
					.strip_prefix("test-run-")
					.and_then(|Text| Text.parse::<u64>().ok())
					.unwrap_or(0);

				Some((Order, Key))
			})
			.collect();

		if Finished.len() <= MaxFinishedRuns {
			return;
		}

		Finished.sort_by_key(|(Order, _)| *Order);

		let Remove = Finished.len() - MaxFinishedRuns;

		for (_, Key) in Finished.into_iter().take(Remove) {
			self.Runs.Remove(&Key);

			self.Outputs.Remove(&Key);

			self.Coverage.Remove(&Key);

			self.Messages.Remove(&Key);
		}
	}
}

/// Notebook registries: documents, editors, kernels, executions and
/// serializers.
pub struct NotebookState {
	/// Document URI key -> `{ uri, viewType, cells, version, dirty }`.
	pub Documents:Registry,

	/// Editor id -> `{ id, uri, viewType, selections, visibleRanges, ... }`.
	pub Editors:Registry,

	/// Kernel handle -> kernel data.
	pub Kernels:Registry,

	/// Detection-task handle -> `{ handle, viewType }`.
	pub KernelDetectionTasks:Registry,

	/// Source-action-provider handle -> `{ handle, viewType }`.
	pub KernelSourceActionProviders:Registry,

	/// Source-action-provider event handle -> change counter.
	pub KernelSourceActions:Registry,

	/// Cell-execution handle -> execution state and updates.
	pub Executions:Registry,

	/// Notebook-execution handle -> execution state.
	pub NotebookExecutions:Registry,

	/// Variable request id -> array of received variables.
	pub Variables:Registry,

	/// Serializer handle -> `{ handle, viewType, options, ... }`.
	pub Serializers:Registry,

	/// Status-bar provider handle -> `{ handle, eventHandle, notebookType }`.
	pub CellStatusBarProviders:Registry,

	/// Cell-status-bar event handle -> change counter.
	pub CellStatusBarEvents:Registry,

	/// Kernel handle -> array of posted messages.
	pub KernelMessages:Registry,

	/// Renderer handle -> array of posted messages.
	pub RendererMessages:Registry,

	/// Monotonic notebook-editor id counter.
	pub NextEditorID:IdCounter,

	/// Monotonic untitled-notebook id counter.
	pub NextDocumentID:IdCounter,

	/// Controller id -> `{ controllerId, notebookType, label }`.
	pub Controllers:Registry,

	/// Renderer id -> renderer registration.
	pub Renderers:Registry,

	/// Monotonic renderer-messaging handle counter.
	pub NextMessagingID:IdCounter,
}

impl Default for NotebookState {
	fn default() -> Self {
		Self {
			CellStatusBarEvents:Registry::new(),

			CellStatusBarProviders:Registry::new(),

			Controllers:Registry::new(),

			Documents:Registry::new(),

			Editors:Registry::new(),

			Executions:Registry::new(),

			KernelDetectionTasks:Registry::new(),

			KernelMessages:Registry::new(),

			KernelSourceActionProviders:Registry::new(),

			KernelSourceActions:Registry::new(),

			Kernels:Registry::new(),

			NextDocumentID:IdCounter::new(1),

			NextEditorID:IdCounter::new(1),

			NextMessagingID:IdCounter::new(1),

			NotebookExecutions:Registry::new(),

			Renderers:Registry::new(),

			RendererMessages:Registry::new(),

			Serializers:Registry::new(),

			Variables:Registry::new(),
		}
	}
}

/// Chat registries: agents, session controllers, context providers and debug
/// plumbing.
pub struct ChatState {
	/// Agent handle -> `{ handle, extensionId, id, metadata }`.
	pub Agents:Registry,

	/// Agent handle -> completions provider registration.
	pub AgentCompletionsProviders:Registry,

	/// Detection-provider handle -> registration.
	pub ParticipantDetectionProviders:Registry,

	/// Session-customization handle -> registration.
	pub SessionCustomizationProviders:Registry,

	/// Prompt-file provider handle -> registration.
	pub PromptFileProviders:Registry,

	/// Session item controller handle -> `{ handle, chatSessionType, ... }`.
	pub SessionItemControllers:Registry,

	/// Session content provider handle -> `{ handle, scheme }`.
	pub SessionContentProviders:Registry,

	/// Context provider handle -> registration.
	pub ContextProviders:Registry,

	/// Context provider handle -> resolved workspace context items.
	pub ContextItems:Registry,

	/// Debug log provider handle -> registration.
	pub DebugLogProviders:Registry,

	/// Chat request id -> array of debug events.
	pub DebugEvents:Registry,

	/// Output renderer view type -> registration.
	pub OutputRenderers:Registry,

	/// Status entry id -> `{ id, state }`.
	pub StatusEntries:Registry,

	/// Quota id -> quota payload.
	pub Quotas:Registry,

	/// Session resource key -> session item.
	pub Sessions:Registry,

	/// Session resource key -> input state groups.
	pub SessionInputStates:Registry,

	/// Customization provider handle -> change counter.
	pub Customizations:Registry,

	/// Prompt-file provider handle -> change counter.
	pub PromptFiles:Registry,

	/// Notification handle -> `{ handle, payload }`.
	pub Notifications:Registry,

	/// Core-debug subscription flag (`"active"` -> boolean).
	pub CoreDebugSubscriptions:Registry,

	/// Active chat session transfer target (`"workspace"` -> payload).
	pub ActiveChatSession:Registry,

	/// Custom chat agent URI -> custom agent DTO.
	pub CustomAgents:Registry,

	/// Instruction file URI -> instruction DTO.
	pub Instructions:Registry,

	/// Skill file URI -> skill DTO.
	pub Skills:Registry,

	/// Slash-command URI -> slash-command DTO.
	pub SlashCommands:Registry,

	/// Hook configuration URI -> hook DTO.
	pub Hooks:Registry,

	/// Agent plugin URI -> plugin DTO.
	pub Plugins:Registry,

	/// Chat session item key -> session item snapshot.
	pub SessionItems:Registry,
}

impl Default for ChatState {
	fn default() -> Self {
		Self {
			ActiveChatSession:Registry::new(),

			Agents:Registry::new(),

			AgentCompletionsProviders:Registry::new(),

			CustomAgents:Registry::new(),

			ContextItems:Registry::new(),

			ContextProviders:Registry::new(),

			CoreDebugSubscriptions:Registry::new(),

			Customizations:Registry::new(),

			DebugEvents:Registry::new(),

			DebugLogProviders:Registry::new(),

			Hooks:Registry::new(),

			Instructions:Registry::new(),

			Notifications:Registry::new(),

			OutputRenderers:Registry::new(),

			ParticipantDetectionProviders:Registry::new(),

			PromptFileProviders:Registry::new(),

			PromptFiles:Registry::new(),

			Plugins:Registry::new(),

			Quotas:Registry::new(),

			SessionContentProviders:Registry::new(),

			SessionCustomizationProviders:Registry::new(),

			SessionInputStates:Registry::new(),

			SessionItemControllers:Registry::new(),

			SessionItems:Registry::new(),

			Sessions:Registry::new(),

			Skills:Registry::new(),

			SlashCommands:Registry::new(),

			StatusEntries:Registry::new(),
		}
	}
}

/// Language-model and tool registries.
pub struct LanguageModelState {
	/// Vendor -> provider registration.
	pub Providers:Registry,

	/// Tool id -> tool registration.
	pub Tools:Registry,

	/// Embedding-provider handle -> registration.
	pub EmbeddingProviders:Registry,

	/// AI embedding-vector provider handle -> registration.
	pub AiEmbeddingVectorProviders:Registry,

	/// Related-information-provider handle -> registration.
	pub RelatedInformationProviders:Registry,

	/// Settings-search-provider handle -> registration.
	pub SettingsSearchProviders:Registry,

	/// File-ignore-provider handle -> registration.
	pub FileIgnoreProviders:Registry,

	/// Chat request id -> `{ from, modelId, messages, options, status }`.
	pub ChatRequests:Registry,

	/// Chat request id -> array of streamed response parts.
	pub Responses:Registry,

	/// Tool call id -> `{ toolId, parameters, progress, result }`.
	pub ToolInvocations:Registry,

	/// Vendor/model selection -> selected model descriptors.
	pub SelectedModels:Registry,

	/// Embedding model -> computed embeddings.
	pub Embeddings:Registry,

	/// Related-information type -> computed information.
	pub RelatedInformation:Registry,

	/// Settings-search handle -> array of search results.
	pub SettingsSearchResults:Registry,

	/// Language-model proxy provider handle -> `{ handle, sidecar }`.
	pub ProxyProviders:Registry,

	/// MCP server-definition provider id -> `{ providerId, handle, sidecar }`.
	pub McpServerDefinitionProviders:Registry,
}

impl Default for LanguageModelState {
	fn default() -> Self {
		Self {
			AiEmbeddingVectorProviders:Registry::new(),

			ChatRequests:Registry::new(),

			EmbeddingProviders:Registry::new(),

			Embeddings:Registry::new(),

			FileIgnoreProviders:Registry::new(),

			McpServerDefinitionProviders:Registry::new(),

			Providers:Registry::new(),

			ProxyProviders:Registry::new(),

			RelatedInformation:Registry::new(),

			RelatedInformationProviders:Registry::new(),

			Responses:Registry::new(),

			SelectedModels:Registry::new(),

			SettingsSearchProviders:Registry::new(),

			SettingsSearchResults:Registry::new(),

			ToolInvocations:Registry::new(),

			Tools:Registry::new(),
		}
	}
}

/// Editor registries: tabs, groups, insets, decorations and text editors.
pub struct EditorState {
	/// Stable tab id -> `{ id, groupId, index, uri, label, active, dirty,
	/// pinned, preview }`.
	pub Tabs:Registry,

	/// Group id -> `{ id, index, active, isActive, viewColumn (1-based), tabs,
	/// activeTab }`; `tabs` holds `{ id, label, uri }` refs in visual order.
	pub Groups:Registry,

	/// Inset handle -> `{ handle, editorId, html, options, messages }`.
	pub Insets:Registry,

	/// Decoration type key -> options.
	pub DecorationTypes:Registry,

	/// Text-editor id -> `{ id, uri, visible, viewColumn, options, selections, reveal }`.
	pub TextEditors:Registry,

	/// Text-editor id -> diff information.
	pub DiffInformation:Registry,

	/// Monotonic tab id counter.
	pub NextTabID:IdCounter,

	/// Monotonic inset id counter.
	pub NextInsetID:IdCounter,

	/// Monotonic editor-group id counter.
	pub NextGroupID:IdCounter,
}

impl Default for EditorState {
	fn default() -> Self {
		Self {
			DecorationTypes:Registry::new(),

			DiffInformation:Registry::new(),

			Groups:Registry::new(),

			Insets:Registry::new(),

			NextGroupID:IdCounter::new(1),

			NextInsetID:IdCounter::new(1),

			NextTabID:IdCounter::new(1),

			Tabs:Registry::new(),

			TextEditors:Registry::new(),
		}
	}
}

/// Power, tunnel, MCP, speech, timeline, localization, logging, sockets,
/// comments, automation, progress and shell-integration registries.
pub struct ServiceState {
	/// Power-save-blocker id -> `{ id, type }`.
	pub PowerSaveBlockers:Registry,

	/// Last observed OS power snapshot (`"current"` -> `{ battery, locked,
	/// thermal, observedAt }`) used by the power monitor to detect changes.
	pub PowerState:Registry,

	/// Tunnel remote address -> tunnel descriptor.
	pub Tunnels:Registry,

	/// Tunnel-provider feature payload.
	pub TunnelProvider:Registry,

	/// Ports-attributes provider handle -> registration.
	pub PortsAttributesProviders:Registry,

	/// Candidate filter setting.
	pub CandidateFilter:Registry,

	/// Candidate port source setting.
	pub CandidatePortSource:Registry,

	/// MCP server id -> server definition.
	pub McpServers:Registry,

	/// MCP collection id -> `{ id, servers }`.
	pub McpCollections:Registry,

	/// MCP server id -> array of received messages.
	pub McpMessages:Registry,

	/// MCP server id -> connection state.
	pub McpState:Registry,

	/// MCP server id -> array of published log entries.
	pub McpLogs:Registry,

	/// Speech-provider handle -> registration.
	pub SpeechProviders:Registry,

	/// Voice-live-provider handle -> registration.
	pub VoiceLiveProviders:Registry,

	/// Speech session id -> array of events.
	pub SpeechEvents:Registry,

	/// Timeline provider id -> registration.
	pub TimelineProviders:Registry,

	/// Workspace timeline provider id -> registration.
	pub WorkspaceTimelineProviders:Registry,

	/// Timeline provider id -> array of change events.
	pub TimelineEvents:Registry,

	/// Bundle key (`extension/language`) -> bundle contents.
	pub LocalizationBundles:Registry,

	/// Logger resource -> logger registration.
	pub Loggers:Registry,

	/// Logger resource -> array of log entries.
	pub LogEntries:Registry,

	/// Managed socket factory id -> registration.
	pub ManagedSocketFactories:Registry,

	/// Managed socket id -> array of lifecycle events.
	pub ManagedSocketEvents:Registry,

	/// Comment controller id -> registration.
	pub CommentControllers:Registry,

	/// Comment thread id -> thread snapshot.
	pub CommentThreads:Registry,

	/// Comment controller id -> commenting ranges.
	pub CommentingRanges:Registry,

	/// Comment-threads-view id -> registration.
	pub CommentThreadsViews:Registry,

	/// Link-presentation provider id -> registration.
	pub LinkPresentationProviders:Registry,

	/// Link-presentation watcher id -> registration.
	pub LinkPresentationWatchers:Registry,

	/// Automation run id -> `{ handle, state }`.
	pub AutomationRuns:Registry,

	/// Automation handle -> state document.
	pub AutomationStates:Registry,

	/// Automation provider handle -> registration.
	pub AutomationProviders:Registry,

	/// Resource-label formatter key -> registration.
	pub ResourceLabelFormatters:Registry,

	/// Code-mapper provider handle -> registration.
	pub CodeMapperProviders:Registry,

	/// Code-mapper request id -> array of streamed edit progress entries.
	pub CodeMapperProgress:Registry,

	/// Browser-tab id -> tab descriptor.
	pub BrowserTabs:Registry,

	/// CDP session id -> session descriptor.
	pub CDPSessions:Registry,

	/// Network connection id -> connection descriptor.
	pub NetworkConnections:Registry,

	/// URI-opener id -> registration.
	pub UriOpeners:Registry,

	/// URI string -> last external-open attempt
	/// (`{ uri, scheme, state, candidates, evaluated, chosen,
	/// targetUri, error, at }`). State machine:
	/// `CandidateListed -> CanOpenEvaluated -> Opened` / `OpenFailed`; opener
	/// entries in `UriOpeners` carry `state: "Registered"`.
	pub UriOpenAttempts:Registry,

	/// Progress handle -> `{ handle, location, options, lastReport }`
	/// (MainThread UI progress reports owned by `OrphanProvider`).
	pub ProgressReports:Registry,

	/// Terminal id -> `{ providerHandle, sideCarIdentifier, terminalId }`
	/// (shell-integration registrations owned by `OrphanProvider`).
	pub ShellIntegrations:Registry,

	/// Share provider id -> registration.
	pub ShareProviders:Registry,

	/// Remote agent host id -> registration.
	pub RemoteAgentHosts:Registry,

	/// Profile-content handler id -> registration.
	pub ProfileContentHandlers:Registry,

	/// Profile-content id -> stored profile document.
	pub ProfileContent:Registry,

	/// Language-feature word definitions (`"current"` -> last accepted list).
	pub WordDefinitions:Registry,

	/// Inline-completions unification state (`"current"` -> last accepted
	/// state).
	pub InlineCompletionsUnificationState:Registry,

	/// New-symbol-names provider handle -> last
	/// `$supportsAutomaticNewSymbolNamesTriggerKind` answer.
	pub NewSymbolNamesTriggerSupport:Registry,

	/// Extension lock id -> `{ id, owner, held }`.
	pub ExtensionLocks:Registry,

	/// Extension id -> activation record.
	pub Extensions:Registry,

	/// Performance mark name -> payload.
	pub PerformanceMarks:Registry,

	/// Custom-editor/document event channel -> array of events.
	pub DocumentEvents:Registry,

	/// Debug session id -> `{ name, cached, ... }` (MainThread debug service).
	pub DebugSessions:Registry,

	/// Registered debug types (`"types"` -> array of type names).
	pub DebugTypes:Registry,

	/// Debug visualizer `extensionId/id` -> registration.
	pub DebugVisualizers:Registry,

	/// Debug visualizer tree key -> registration.
	pub DebugVisualizerTrees:Registry,

	/// Registered task systems keyed by scheme.
	pub TaskSystems:Registry,

	/// Supported task execution kinds (`"flags"` -> payload).
	pub TaskSupportedExecutions:Registry,

	/// Custom task execution id -> completion result.
	pub CustomExecutions:Registry,

	/// Monotonic power-blocker id counter.
	pub NextBlockerID:IdCounter,

	/// Monotonic tunnel id counter.
	pub NextTunnelID:IdCounter,

	/// Monotonic network-connection id counter.
	pub NextConnectionID:IdCounter,

	/// Monotonic browser-tab id counter.
	pub NextBrowserTabID:IdCounter,

	/// Monotonic comment-thread id counter.
	pub NextThreadID:IdCounter,

	/// Monotonic link-presentation watcher id counter.
	pub NextWatcherID:IdCounter,

	/// Monotonic automation run id counter.
	pub NextAutomationID:IdCounter,

	/// Authentication provider id -> `{ providerId, label, handle, sidecar,
	/// options }`.
	pub AuthenticationProviders:Registry,

	/// `providerId/sessionId` -> authentication session DTO.
	pub AuthenticationSessions:Registry,

	/// Diagnostic collection handle -> `{ handle, name }`.
	pub DiagnosticCollections:Registry,

	/// Quick-pick controller session id -> session snapshot.
	pub QuickPickSessions:Registry,

	/// Input-box controller session id -> session snapshot.
	pub InputBoxSessions:Registry,

	/// Language status item handle -> language status item DTO.
	pub LanguageStatusItems:Registry,

	/// Language id -> language configuration DTO.
	pub LanguageConfigurations:Registry,

	/// Test follow-up provider handle -> `{ handle, sidecar }`.
	pub TestFollowupProviders:Registry,

	/// Debug adapter tracker factory key -> `{ debugType, handle, sidecar }`.
	pub DebugTrackerFactories:Registry,

	/// Quick-diff provider handle -> quick-diff provider DTO.
	pub QuickDiffProviders:Registry,

	/// Terminal quick-fix provider handle -> `{ handle, sidecar }`.
	pub TerminalQuickFixProviders:Registry,

	/// Terminal completion provider handle -> `{ handle, sidecar }`.
	pub TerminalCompletionProviders:Registry,

	/// Chat custom-agent provider id -> `{ providerId, handle, sidecar }`.
	pub ChatCustomAgentProviders:Registry,

	/// Chat instructions provider id -> `{ providerId, handle, sidecar }`.
	pub ChatInstructionsProviders:Registry,

	/// Chat skill provider id -> `{ providerId, handle, sidecar }`.
	pub ChatSkillProviders:Registry,

	/// Chat hook provider id -> `{ providerId, handle, sidecar }`.
	pub ChatHookProviders:Registry,

	/// Chat mapped-edits provider key -> `{ handle, sidecar, selector }`.
	pub ChatMappedEditsProviders:Registry,

	/// Monotonic diagnostic-collection handle counter.
	pub NextDiagnosticCollectionID:IdCounter,

	/// Monotonic progress-report handle counter.
	pub NextProgressID:IdCounter,

	/// Monotonic quick-pick session id counter.
	pub NextQuickPickID:IdCounter,

	/// Monotonic input-box session id counter.
	pub NextInputBoxID:IdCounter,

	/// Monotonic language status item handle counter.
	pub NextLanguageStatusID:IdCounter,

	/// Monotonic chat status item handle counter.
	pub NextChatStatusID:IdCounter,

	/// Extension identifier -> array of secret key names stored in this
	/// session (the OS keyring exposes no key enumeration API).
	pub SecretKeys:Registry,

	/// File-search provider scheme -> `{ scheme, handle, sidecar }`.
	pub FileSearchProviders:Registry,

	/// Text-search provider scheme -> `{ scheme, handle, sidecar }`.
	pub TextSearchProviders:Registry,

	/// Canonical-URI provider scheme -> `{ scheme, handle, sidecar }`.
	pub CanonicalUriProviders:Registry,

	/// Edit-session identity provider scheme -> `{ scheme, handle, sidecar }`.
	pub EditSessionIdentityProviders:Registry,

	/// AI text-search provider handle -> `{ handle, sidecar }`.
	pub AITextSearchProviders:Registry,
}

impl Default for ServiceState {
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

			McpCollections:Registry::new(),

			McpLogs:Registry::new(),

			McpMessages:Registry::new(),

			McpServers:Registry::new(),

			McpState:Registry::new(),

			NetworkConnections:Registry::new(),

			NextAutomationID:IdCounter::new(1),

			NextBlockerID:IdCounter::new(1),

			NextBrowserTabID:IdCounter::new(1),

			NextChatStatusID:IdCounter::new(1),

			NextConnectionID:IdCounter::new(1),

			NextDiagnosticCollectionID:IdCounter::new(1),

			NextProgressID:IdCounter::new(1),

			NextInputBoxID:IdCounter::new(1),

			NextLanguageStatusID:IdCounter::new(1),

			NextQuickPickID:IdCounter::new(1),

			NextThreadID:IdCounter::new(1),

			NextTunnelID:IdCounter::new(1),

			NextWatcherID:IdCounter::new(1),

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

			UriOpeners:Registry::new(),

			UriOpenAttempts:Registry::new(),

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

			CanonicalUriProviders:Registry::new(),

			EditSessionIdentityProviders:Registry::new(),

			AITextSearchProviders:Registry::new(),
		}
	}
}

/// Aggregate MainThread feature state stored in `FeatureState::State`.
pub struct State {
	/// Testing registries.
	pub Testing:TestingState,

	/// Notebook registries.
	pub Notebooks:NotebookState,

	/// Chat registries.
	pub Chat:ChatState,

	/// Language-model and tool registries.
	pub LanguageModels:LanguageModelState,

	/// Editor registries.
	pub Editors:EditorState,

	/// Power, tunnel, MCP, speech, timeline and service registries.
	pub Services:ServiceState,
}

impl Default for State {
	fn default() -> Self {
		Self {
			Chat:Default::default(),

			Editors:Default::default(),

			LanguageModels:Default::default(),

			Notebooks:Default::default(),

			Services:Default::default(),

			Testing:Default::default(),
		}
	}
}
