//! # LibraryMountain::Test::Depth: static gates for the depth features
//!
//! ## Contract
//!
//! - `Configuration_SetValue_Writes_Nested_Leaves_And_Refuses_Empty`: drives
//!   the public `MergedConfigurationStateDTO::SetValue`/`GetValue` contract:
//!   `a.b` stores the leaf under its parent object, a scalar intermediate is
//!   replaced by an object, and an empty path is refused.
//! - `Configuration_State_Keeps_Global_And_Memory_Layers`: drives the public
//!   `ConfigurationState::State`: `SetGlobalValue("a.b")` nests under `a`, the
//!   in-memory layer round-trips, and a too-deep path leaves the global tree
//!   unchanged.
//! - `Configuration_Memory_MultiRoot_And_Inspect_Are_Wired`: source gate over
//!   `ConfigurationProvider/{Loading,UpdateValue,InspectValue}.rs`,
//!   `EnvironmentProvider.rs` and `DispatchMatch.rs`: the memory layer is
//!   merged on re-merge/read, `InspectValue` fills `MemoryValue` and
//!   `LanguageIdentifiers`, and both environment lookup and
//!   `mountain_get_configuration` go through `EffectiveConfigurationForRead`.
//! - `Power_Monitor_And_Notifiers_Are_Wired`: `MainThreadServices.rs` exposes
//!   `StartPowerMonitor`, polls battery/thermal/lock state, sends
//!   `ExtHostPower$onDidChangeOnBatteryPower` / `$onDidChangeThermalState` /
//!   `$onDidLockScreen` / `$onDidUnlockScreen` / `$onDidSuspend` /
//!   `$onDidResume`, and exposes `NotifyWillShutdown`/`NotifySpeedLimit`
//!   (`$onWillShutdown` / `$onDidChangeSpeedLimit`); `Binary/Main/Entry/Run.rs`
//!   calls `StartPowerMonitor`.
//! - `Logger_SetLogLevel_Forwards_To_ExtHost`: `DispatchMatch.rs` handles
//!   `logger:setLogLevel` and forwards `ExtHostLoggerService$setLogLevel`.
//! - `Debug_Rename_Rejects_Unknown_Session`: `Debug.rs` resolves the live
//!   session through `GetDebugSession`, returns `Unknown debug session` for a
//!   missing one, and sends `$acceptDebugSessionNameChanged`.
//! - `Debug_And_Task_Ipc_Routes_Delegate_To_Providers`: `DispatchMatch.rs`
//!   delegates `debug:*`/`debug.*` to `WindServiceHandlers::Debug::route` and
//!   `tasks:*`/`tasks.*` to `Track/.../Task::RouteCommand`; the Debug router
//!   handles the Grove dot registrations, active-session/console/stack and
//!   source-URI queries, and breakpoints through `Debug::Trait`; the Task
//!   router claims the native IPC task commands.
//! - `Comments_Trait_Callers_Reach_Reverse_Senders`: `MainThreadServices.rs`
//!   calls `SendCreateCommentThreadTemplate`,
//!   `SendUpdateCommentThreadTemplate`, `SendDeleteCommentThread` and
//!   `SendSetActiveComment` from the comment actions; `CommentsProvider.rs`
//!   defines those senders.
//! - `LanguageFeature_Metadata_Persists_Options`: `Metadata.rs` exposes
//!   `CanonicalLegend`, `RegistrationMetadata` and
//!   `NormalizeSemanticTokenReply`; the provider exposes registration metadata.
//! - `Auth_Challenge_And_Dynamic_Provider_Callers`: `Common`'s authentication
//!   trait declares `GetSessionsFromChallenges`, `CreateSessionFromChallenges`,
//!   `RegisterDynamicAuthProvider` and `RegisterXaaAuthProvider`, and
//!   `AuthenticationProvider.rs` implements them with the matching reverse
//!   routes.
//! - `Notebook_Trait_Callers_Reach_Reverse_Routes`: `Common`'s notebook trait
//!   declares `SearchInNotebooks`, `ExecuteCells` and `CancelCells`, and
//!   `NotebookProvider.rs` forwards them to
//!   `ExtHostNotebook$searchInNotebooks`, `ExtHostNotebookKernels$executeCells`
//!   and `$cancelCells`.
//! - `TreeView_Carries_Full_Item_And_View_State`: `Common`'s
//!   `TreeView::DTO::Item::Struct` has `CheckboxState`, the view state DTO
//!   holds `Title`/`Description`/`Message`/`Badge`, and `StatePersistence.rs`
//!   persists/restores them.
//! - `Search_Regex_Captures_Are_Reported`: `SearchProvider.rs` extracts
//!   `CaptureGroup`s from the matcher's captures and stores them on
//!   `TextMatch.captures`.
//! - `FileSystem_Atomic_Write_And_Trash`: `WriteOperations.rs` stages writes
//!   through a sibling temp file and moves deletes to the OS trash through
//!   `MoveItemToTrash`; `Bridge.rs` clears `useTrash` for providers without
//!   `CapabilityTrash`.
//! - `Keybinding_Malformed_File_Is_Backed_Up`: `KeybindingProvider.rs` writes a
//!   `.backup` sibling for a malformed keybindings file and reports
//!   `keybindings-malformed`.
//! - `Snippet_Expansion_Supports_Variables`: `MainThreadEditors.rs` expands
//!   snippet variables through `SnippetContext`/`ExpandSnippetVariable` from
//!   `ExpandSnippet`.
//! - `Hover_And_CodeAction_Contexts_Are_Forwarded`: `LanguageFeatures.rs`
//!   forwards the `provideHover` context (`includeDeclaration`, `verbosity`)
//!   and the `provideCodeActions` context to the provider.
//! - `Model_Revert_Encoding_Readonly_Routes_Exist`: `ModelRouter.rs` routes
//!   `Model_Revert`/`Model_Set_Encoding`/`Model_Set_Readonly`, `Wind` and
//!   `Common` channel tables list `model:revert`, `model:setEncoding` and
//!   `model:setReadonly`, and `DispatchMatch.rs` sends every `model:` command
//!   through `ModelRouter`.
//! - `Update_AutoReply_Gallery_And_DocumentDiff_Are_Wired`: `TerminalRouter.rs`
//!   accepts the object and positional `localPty:installAutoReply` shapes with
//!   `useCustomAnswer` and protects a custom rule from a default overwrite;
//!   `GalleryManifest.rs` serves
//!   `getReadme`/`getChangelog`/`getAsset`/`getAssetUri` through
//!   `resourceUrlTemplate` and refuses unsafe asset paths; and
//!   `MainThreadServices.rs`'s `computeDocumentDiff` answers the full `{
//!   changes, identical, moves, quitEarly }` DTO with inner ranges and the
//!   LCS/coarse fallback helpers.
//! - `Canonical_Uri_EditSession_Terminal_Comments_QuickInput_Are_Wired`:
//!   `WorkspaceProvider.rs` sends `ExtHostWorkspace$provideCanonicalUri` and
//!   the three edit-session-identity routes with `registered -> requested ->
//!   replied/matched` provider state; `Track/.../Workspace.rs` stores/removes
//!   `CanonicalUriProviders`/`EditSessionIdentityProviders`; `WindowProvider`
//!   emits `sky://quickpick/hide`/`sky://input-box/hide`;
//!   `MainThreadLanguageModels.rs` cancels a settings search by `searchId`;
//!   `WebviewProvider.rs` stores and emits the forwarded serializer options;
//!   `TerminalProvider.rs`/`Terminal.rs` inject the shell-integration scripts
//!   and `VSCODE_NONCE`, and `OrphanProvider::Clear_On_Reconnect` clears the
//!   phase rows; Rest `CELExposeAccessor.ts` exposes `ICommentService` and
//!   `IWebviewService`; Sky `InstallComments` seeds/forwards the active thread,
//!   `InstallProgressTerminalWorkSpace` verifies the nonce,
//!   `InstallEditorOperations` paints insets, `InstallSearch` forwards
//!   cancellation and `InstallUIRequests` handles the hide channels.
//! - `Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired`:
//!   `Workspace.rs`/`InstallEditorAndOutput.ts`/`CELExposeAccessor.ts` target
//!   `ITextFileService.save`/`saveAs` for `workspace.save(uri)`/`saveAs(uri)`;
//!   `MainThreadEditors.rs` emits `sky://editor/tab-close`/
//!   `sky://editor/tab-group-close` and `InstallEditorOperations.ts` closes
//!   through `EditorGroups`; `DispatchMatch.rs` preserves Sky's tab `input`
//!   descriptor and `EditorFlow.ts` maps `TabInputKind`;
//!   `CommentsProvider.rs` builds `CommentsSnapshot` and `DispatchMatch.rs`
//!   answers `sky:comments:snapshot`; `MainThreadNotebooks.rs` emits the
//!   editor-properties/document-changed channels and `InstallNotebooks.ts`
//!   forwards them; `Reverse.ts` preserves `{ light, dark }` tree icons and
//!   `InstallTreeView.ts` emits the pair; `SearchProvider.rs` sorts before
//!   paginating; `KeybindingProvider.rs` recovers malformed entries per
//!   entry; `SynchronizationProvider.rs` validates the `updatedAt`/`data`
//!   envelope; `DebugProvider.rs` and the three adapter readers route DAP
//!   messages through `ObserveDapMessage`; `Webview/Provider.rs` accepts
//!   serializer `Options` and `WebviewProvider.rs` stores/emits them;
//!   `LocalizationProvider.rs` substitutes `{0}`/`{1}` placeholders in one
//!   pass; `UserInterfaceProvider.rs` refuses non-path dialog results; and
//!   `Air/Updates/UpdateManager.rs` verifies Ed25519 signatures fail-closed.
//! - `SCM_Terminal_Search_FileSystem_FileWatcher_Git_Are_Wired`: source gate
//!   over the Track `SCM`/`Terminal`/`Search`/`FileSystem`/`FileWatcher`/`Git`
//!   domains, their Environment providers and the Wind service handlers: SCM
//!   provider/group/input-box/quick-diff/history/commands arms and provider
//!   helpers, `scm:getSourceControls` delegating to
//!   `SourceControlManagement::Provider::Trait::GetSourceControls`, terminal
//!   create/send/dispose/resize/process/profile/link/completion/quick-fix/
//!   environment-collection arms with PTY/profile/shell integration,
//!   `findFiles`/`findTextInFiles`/`Search.TextSearch`/result batches plus
//!   `PruneSearchProviders` wired from the shared `$unregisterProvider` atom,
//!   file-system read/write/stat/directory/delete/rename/copy/activation/change
//!   arms with the scheme-bridge `ResolveSchemePair`/`Bridge` paths, watcher
//!   register/watch/status/unwatch with provider-scheme `Bridge::Watch` and
//!   `$onFileEvent` delivery, and `$gitExec`'s 30 s timeout/JSON envelope. Also
//!   asserts the deduplicated helpers (`ProviderIDParamOf`, `ResourceOf`) are
//!   gone.
//! - `MainThread_Families_Share_Utilities_And_Drop_Dead_Fallback_Arms`: source
//!   gate over `MainThread/Utilities.rs`, the chat/language-model/notebook/
//!   testing/service family files, `MainThread.rs`, `TestProvider.rs` and
//!   `AuthenticationProvider.rs`: the shared handle/argument/clock/reverse
//!   helpers live once in `Utilities`, `RunStatusFromResults`, `SessionKey` and
//!   `EmitCommentsChanged` are imported from their owner modules, and the
//!   fallback match no longer duplicates family-owned arms.
//! - `SemanticTokens_LegacyAudit_HostStubs_Are_Wired`: source gate over the
//!   semantic-token, legacy-audit and host-stub edits:
//!   `ProvideSemanticTokensFull`/`ProvideDocumentRangeSemanticTokens` and the
//!   IPC `LanguageFeatures` handler thread `previousResultId` (full forwards it,
//!   range keeps it as cache bookkeeping because the compiled extHost range
//!   method takes none), `Cocoon/Protocol/Reverse.ts` re-states both semantic
//!   token routes with the string-to-adapter-id coercion, and Sky's
//!   `InstallLanguageFeatures` caches the handle-scoped result id; the legacy
//!   typed gRPC handler families are marked `## Legacy` with the contract and
//!   `TasksProvider` provenance corrected; the Tauri host stubs document their
//!   `## Limits`; `Cocoon/Protocol/Relay.ts` documents the 120 s quick-open
//!   waiter fallback; AI settings-search cancellation reaches the in-flight
//!   `$startSearch` request; `MainThreadNotebooks` handles unknown-document
//!   `createExecution` and `editType` 3 `executionSummary`; the native explorer
//!   provider is gone; and the placeholder RPC modules are marked legacy.
//!
//! ## Limits
//!
//! - The source gates read the checked-in Rust/TypeScript files with `std::fs`;
//!   they prove the wiring markers exist, not that every runtime path executes
//!   end to end. The two configuration gates call the public Rust API directly.
//! - The keybinding backup gate reads the current `KeybindingProvider.rs`
//!   contract (dynamic keybindings file). A malformed *entry* in the user
//!   keybindings.json is skipped per entry while the remaining entries apply;
//!   only a non-array file backs up its bytes and emits
//!   `keybindings-malformed`. Per-entry recovery is covered by the provider
//!   contract, not by a runtime test here.
//! - No Tauri `AppHandle`, extension host or OS power API is constructed.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_mut
)]

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::MergedConfigurationStateDTO::MergedConfigurationStateDTO,
	State::ConfigurationState::State as ConfigurationState,
};

/// Root of the Mountain crate.
fn Root() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

/// Reads one repository file relative to the Mountain crate root.
fn Read(Relative:&str) -> String {
	let Path = Root().join(Relative);

	std::fs::read_to_string(&Path)
		.unwrap_or_else(|Error| panic!("read {}: {Error}", Path.display()))
}

/// Asserts `Text` contains every marker in `Markers`.
fn Contains_All(Text:&str, Label:&str, Markers:&[&str]) {
	for Marker in Markers {
		assert!(
			Text.contains(Marker),
			"{Label}: missing source marker {Marker:?}"
		);
	}
}

#[test]
fn Configuration_SetValue_Writes_Nested_Leaves_And_Refuses_Empty() {
	let mut Dto = MergedConfigurationStateDTO::Create(json!({}));

	Dto.SetValue("editor.fontSize", json!(16)).expect("set leaf");

	assert_eq!(Dto.GetValue(Some("editor.fontSize")), json!(16));

	assert_eq!(
		Dto.GetValue(Some("editor")),
		json!({ "fontSize": 16 }),
		"a.b must store b under a, never replace a"
	);

	Dto.SetValue("editor.tabSize", json!(4)).expect("set sibling");

	assert_eq!(
		Dto.GetValue(Some("editor")),
		json!({ "fontSize": 16, "tabSize": 4 })
	);

	assert!(Dto.SetValue("", json!(1)).is_err(), "empty path must be refused");

	let mut Scalar =
		MergedConfigurationStateDTO::Create(json!({ "editor": "on" }));

	Scalar
		.SetValue("editor.fontSize", json!(14))
		.expect("replace scalar intermediate");

	assert_eq!(Scalar.GetValue(Some("editor")), json!({ "fontSize": 14 }));
}

#[test]
fn Configuration_State_Keeps_Global_And_Memory_Layers() {
	let State = ConfigurationState::default();

	State.SetGlobalValue("editor.fontSize", json!(16));

	assert_eq!(
		State.GetGlobalConfiguration(),
		json!({ "editor": { "fontSize": 16 } })
	);

	State.SetMemoryConfiguration(json!({ "editor.fontSize": 20 }));

	assert_eq!(
		State.GetMemoryConfiguration(),
		json!({ "editor.fontSize": 20 })
	);

	let Deep =
		(0..52).map(|Index| format!("k{Index}")).collect::<Vec<_>>().join(".");

	State.SetGlobalValue(&Deep, json!(1));

	assert_eq!(
		State.GetGlobalConfiguration(),
		json!({ "editor": { "fontSize": 16 } }),
		"a refused path must leave the global tree unchanged"
	);
}

#[test]
fn Configuration_Memory_MultiRoot_And_Inspect_Are_Wired() {
	let Loading = Read(
		"Configuration/Source/Environment/ConfigurationProvider/Loading.rs",
	);

	Contains_All(
		&Loading,
		"Loading.rs",
		&[
			"GetMemoryConfiguration",
			"NormalizedMemory",
			"MergeSettingsTrees",
			"EffectiveConfigurationForRead",
			"LanguageIdentifiersFor",
		],
	);

	let UpdateValue = Read(
		"Configuration/Source/Environment/ConfigurationProvider/UpdateValue.rs",
	);

	Contains_All(
		&UpdateValue,
		"UpdateValue.rs",
		&[
			"Target::Enum::Memory",
			"MemoryConfiguration",
			"ApplySettingsWrite",
			"super::Loading::Fn",
		],
	);

	let InspectValue = Read(
		"Configuration/Source/Environment/ConfigurationProvider/InspectValue.rs",
	);

	Contains_All(
		&InspectValue,
		"InspectValue.rs",
		&["MemoryValue", "LanguageIdentifiers", "LanguageValueFor"],
	);

	let EnvironmentProvider =
		Read("Configuration/Source/Environment/EnvironmentProvider.rs");

	Contains_All(
		&EnvironmentProvider,
		"EnvironmentProvider.rs",
		&["EffectiveConfigurationForRead"],
	);

	let DispatchMatch =
		Read("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&["\"mountain_get_configuration\"", "EffectiveConfigurationForRead"],
	);
}

#[test]
fn Power_Monitor_And_Notifiers_Are_Wired() {
	let Services = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices.rs",
	);

	Contains_All(
		&Services,
		"MainThreadServices.rs",
		&[
			"pub fn StartPowerMonitor",
			"fn EnsurePowerMonitor",
			"ExtHostPower$onDidChangeOnBatteryPower",
			"ExtHostPower$onDidChangeThermalState",
			"ExtHostPower$onDidLockScreen",
			"ExtHostPower$onDidUnlockScreen",
			"ExtHostPower$onDidSuspend",
			"ExtHostPower$onDidResume",
			"ExtHostPower$onWillShutdown",
			"ExtHostPower$onDidChangeSpeedLimit",
			"pub async fn NotifyWillShutdown",
			"pub async fn NotifySpeedLimit",
		],
	);

	let Run = Read("Configuration/Source/Binary/Main/Entry/Run.rs");

	Contains_All(&Run, "Run.rs", &["StartPowerMonitor"]);
}

#[test]
fn Logger_SetLogLevel_Forwards_To_ExtHost() {
	let DispatchMatch =
		Read("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&["\"logger:setLogLevel\"", "ExtHostLoggerService$setLogLevel"],
	);
}

#[test]
fn Debug_Rename_Rejects_Unknown_Session() {
	let Debug = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Debug.rs",
	);

	Contains_All(
		&Debug,
		"Debug.rs",
		&[
			"\"setDebugSessionName\"",
			"GetDebugSession(&SessionID)",
			"Unknown debug session",
			"$acceptDebugSessionNameChanged",
		],
	);
}

#[test]
fn Debug_And_Task_Ipc_Routes_Delegate_To_Providers() {
	let DispatchMatch =
		Read("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&[
			"Debug::route(",
			"Task::RouteCommand(",
			"command.starts_with(\"debug:\") || command.starts_with(\"debug.\")",
			"command.starts_with(\"tasks:\") || command.starts_with(\"tasks.\")",
		],
	);

	let Debug = Read("Configuration/Source/IPC/WindServiceHandlers/Debug.rs");

	Contains_All(
		&Debug,
		"Debug.rs",
		&[
			"\"debug:activeDebugSession\"",
			"\"debug:activeDebugConsole\"",
			"\"debug:activeStackItem\"",
			"\"debug:asDebugSourceUri\"",
			"\"debug.registerDebugConfigurationProvider\"",
			"\"debug.registerDebugAdapterDescriptorFactory\"",
			"\"debug.registerDebugAdapterTrackerFactory\"",
			".AddBreakpoints(Breakpoints)",
			".RemoveBreakpoints(Breakpoints)",
		],
	);

	let Task = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Task.rs",
	);

	Contains_All(
		&Task,
		"Task.rs",
		&[
			"pub fn HandlesCommand",
			"pub async fn RouteCommand",
			"\"tasks:taskExecutions\"",
			"RegisterTaskProvider(TaskType, Handle, Sidecar)",
		],
	);
}

#[test]
fn Comments_Trait_Callers_Reach_Reverse_Senders() {
	let Services = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices.rs",
	);

	Contains_All(
		&Services,
		"MainThreadServices.rs",
		&[
			"SendCreateCommentThreadTemplate",
			"SendUpdateCommentThreadTemplate",
			"SendDeleteCommentThread",
			"SendSetActiveComment",
		],
	);

	let Comments = Read("Configuration/Source/Environment/CommentsProvider.rs");

	Contains_All(
		&Comments,
		"CommentsProvider.rs",
		&[
			"pub async fn SendProvideCommentingRanges",
			"pub async fn SendCreateCommentThreadTemplate",
			"pub async fn SendUpdateCommentThreadTemplate",
			"pub async fn SendDeleteCommentThread",
			"pub async fn SendSetActiveComment",
			"pub async fn SendToggleReaction",
			"ExtHostComments$provideCommentingRanges",
			"ExtHostComments$createCommentThreadTemplate",
			"ExtHostComments$updateCommentThreadTemplate",
			"ExtHostComments$deleteCommentThread",
			"ExtHostComments$setActiveComment",
			"ExtHostComments$toggleReaction",
		],
	);
}

#[test]
fn LanguageFeature_Metadata_Persists_Options() {
	let Metadata = Read(
		"Configuration/Source/Environment/LanguageFeatureProvider/Metadata.rs",
	);

	Contains_All(
		&Metadata,
		"Metadata.rs",
		&[
			"CanonicalLegend",
			"NormalizeSemanticTokenReply",
			"RegistrationMetadata",
			"LegendOf",
		],
	);

	let Provider =
		Read("Configuration/Source/Environment/LanguageFeatureProvider.rs");

	Contains_All(
		&Provider,
		"LanguageFeatureProvider.rs",
		&["Metadata::RegistrationMetadata"],
	);
}

#[test]
fn Auth_Challenge_And_Dynamic_Provider_Callers() {
	let Trait = Read("../Common/Configuration/Source/Authentication.rs");

	Contains_All(
		&Trait,
		"Common Authentication.rs",
		&[
			"async fn GetSessionsFromChallenges",
			"async fn CreateSessionFromChallenges",
			"async fn RegisterDynamicAuthProvider",
			"async fn RegisterXaaAuthProvider",
		],
	);

	let Provider =
		Read("Configuration/Source/Environment/AuthenticationProvider.rs");

	Contains_All(
		&Provider,
		"AuthenticationProvider.rs",
		&[
			"async fn GetSessionsFromChallenges",
			"async fn CreateSessionFromChallenges",
			"async fn RegisterDynamicAuthProvider",
			"async fn RegisterXaaAuthProvider",
			"\"getSessionsFromChallenges\"",
			"\"createSessionFromChallenges\"",
			"\"registerDynamicAuthProvider\"",
			"\"registerXaaAuthProvider\"",
		],
	);
}

#[test]
fn Notebook_Trait_Callers_Reach_Reverse_Routes() {
	let Trait = Read("../Common/Configuration/Source/Notebook.rs");

	Contains_All(
		&Trait,
		"Common Notebook.rs",
		&[
			"async fn SearchInNotebooks",
			"async fn ExecuteCells",
			"async fn CancelCells",
		],
	);

	let Provider = Read("Configuration/Source/Environment/NotebookProvider.rs");

	Contains_All(
		&Provider,
		"NotebookProvider.rs",
		&[
			"async fn SearchInNotebooks",
			"async fn ExecuteCells",
			"async fn CancelCells",
			"ExtHostNotebook$searchInNotebooks",
			"ExtHostNotebookKernels$executeCells",
			"ExtHostNotebookKernels$cancelCells",
		],
	);
}

#[test]
fn TreeView_Carries_Full_Item_And_View_State() {
	let Item = Read("../Common/Configuration/Source/TreeView/DTO/Item.rs");

	Contains_All(
		&Item,
		"Common TreeView Item.rs",
		&["pub CheckboxState:Option<Value>"],
	);

	let ViewState =
		Read("Configuration/Source/ApplicationState/DTO/TreeViewStateDTO.rs");

	Contains_All(
		&ViewState,
		"TreeViewStateDTO.rs",
		&[
			"pub Title:Option<String>",
			"pub Description:Option<String>",
			"pub Message:Option<String>",
			"pub Badge:Option<String>",
		],
	);

	let Persistence = Read(
		"Configuration/Source/Environment/TreeViewProvider/StatePersistence.rs",
	);

	Contains_All(
		&Persistence,
		"StatePersistence.rs",
		&[
			"pub(super) async fn PersistTreeViewState",
			"pub(super) async fn RestoreTreeViewState",
			"TreeViewRestoreState",
		],
	);
}

#[test]
fn Search_Regex_Captures_Are_Reported() {
	let Search = Read("Configuration/Source/Environment/SearchProvider.rs");

	Contains_All(
		&Search,
		"SearchProvider.rs",
		&[
			"struct CaptureGroup",
			"captures:Vec<CaptureGroup>",
			"CaptureCount",
			"new_captures()",
		],
	);
}

#[test]
fn FileSystem_Atomic_Write_And_Trash() {
	let WriteOperations = Read(
		"Configuration/Source/Environment/FileSystemProvider/WriteOperations.rs",
	);

	Contains_All(
		&WriteOperations,
		"WriteOperations.rs",
		&["MoveItemToTrash", "tmp-", "WriteFileImpl", "DeleteImpl"],
	);

	let Bridge =
		Read("Configuration/Source/Environment/FileSystemProvider/Bridge.rs");

	Contains_All(&Bridge, "Bridge.rs", &["CapabilityTrash", "useTrash"]);
}

#[test]
fn Keybinding_Malformed_File_Is_Backed_Up() {
	let Keybinding =
		Read("Configuration/Source/Environment/KeybindingProvider.rs");

	Contains_All(
		&Keybinding,
		"KeybindingProvider.rs",
		&[
			"BackupPath",
			"A backup could not be saved",
			"\"keybindings-malformed\"",
		],
	);
}

#[test]
fn Snippet_Expansion_Supports_Variables() {
	let Editors = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadEditors.rs",
	);

	Contains_All(
		&Editors,
		"MainThreadEditors.rs",
		&[
			"struct SnippetContext",
			"fn ExpandSnippetVariable",
			"fn ExpandSnippetBraced",
			"fn ExpandSnippet(",
			"pub fn TryInsertSnippet",
		],
	);
}

#[test]
fn Hover_And_CodeAction_Contexts_Are_Forwarded() {
	// Covers the live JSON-IPC Track path (`language:provideHover` /
	// `language:provideCodeActions` ->
	// `CreateEffectForRequest::LanguageFeatures`
	// -> `Environment::ProvideCodeActions`). The legacy typed gRPC
	// `CocoonService` Provider handlers were unreachable and are not what this
	// test reads.
	let LanguageFeatures = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/LanguageFeatures.rs",
	);

	Contains_All(
		&LanguageFeatures,
		"LanguageFeatures.rs",
		&[
			"\"provideHover\"",
			"includeDeclaration",
			"verbosity",
			"\"provideCodeActions\"",
			"ProvideCodeActions(URI, Range, Context)",
		],
	);
}

#[test]
fn Model_Revert_Encoding_Readonly_Routes_Exist() {
	let ModelRouter = Read(
		"Configuration/Source/IPC/WindServiceHandlers/Model/ModelRouter.rs",
	);

	Contains_All(
		&ModelRouter,
		"ModelRouter.rs",
		&["Model_Revert", "Model_Set_Encoding", "Model_Set_Readonly"],
	);

	let WindChannel = Read("../Wind/Source/IPC/Channel.ts");

	Contains_All(
		&WindChannel,
		"Wind Channel.ts",
		&["model:revert", "model:setEncoding", "model:setReadonly"],
	);

	let CommonChannel = Read("../Common/Configuration/Source/IPC/Channel.rs");

	Contains_All(
		&CommonChannel,
		"Common Channel.rs",
		&[
			"ModelRevert",
			"ModelSetEncoding",
			"ModelSetReadonly",
			"model:revert",
			"model:setEncoding",
			"model:setReadonly",
		],
	);

	let DispatchMatch =
		Read("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&["starts_with(\"model:\")", "Model::ModelRouter::route"],
	);
}

#[test]
fn Update_AutoReply_Gallery_And_DocumentDiff_Are_Wired() {
	let TerminalRouter = Read(
		"Configuration/Source/IPC/WindServiceHandlers/Terminal/TerminalRouter.rs",
	);

	Contains_All(
		&TerminalRouter,
		"TerminalRouter.rs",
		&[
			"Local_Pty_Install_Auto_Reply",
			"useCustomAnswer",
			"UseCustomAnswer:UseCustom",
			"A default answer never replaces a custom one",
		],
	);

	let Gallery = Read(
		"Configuration/Source/IPC/WindServiceHandlers/Extensions/GalleryManifest.rs",
	);

	Contains_All(
		&Gallery,
		"GalleryManifest.rs",
		&[
			"\"getReadme\"",
			"\"getChangelog\"",
			"\"getAsset\"",
			"\"getAssetUri\"",
			"unsafe asset path",
			"resourceUrlTemplate",
		],
	);

	let Services = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices.rs",
	);

	Contains_All(
		&Services,
		"MainThreadServices.rs",
		&[
			"\"computeDocumentDiff\"",
			"\"changes\": Changes",
			"\"identical\": Identical",
			"\"moves\": []",
			"\"quitEarly\": QuitEarly",
			"\"innerChanges\": InnerChanges",
			"\"modifiedRange\"",
			"\"originalRange\"",
			"fn DocumentDiffLcs(",
			"fn DocumentDiffCoarse(",
		],
	);
}

#[test]
fn Canonical_Uri_EditSession_Terminal_Comments_QuickInput_Are_Wired() {
	let WorkspaceProvider =
		Read("Configuration/Source/Environment/WorkspaceProvider.rs");

	Contains_All(
		&WorkspaceProvider,
		"WorkspaceProvider.rs",
		&[
			"CanonicalUriProviders",
			"EditSessionIdentityProviders",
			"ProvideCanonicalUri",
			"CanonicalUriForTrust",
			"IsResourceTrusted",
			"ExtHostWorkspace$provideCanonicalUri",
			"GetEditSessionIdentifier",
			"MatchEditSessionIdentity",
			"WillCreateEditSessionIdentity",
			"AnnounceWorkspaceFolderIdentity",
			"ExtHostWorkspace$getEditSessionIdentifier",
			"ExtHostWorkspace$provideEditSessionIdentityMatch",
			"ExtHostWorkspace$onWillCreateEditSessionIdentity",
			"UnregisterCanonicalUriProvider",
			"UnregisterEditSessionIdentityProvider",
			"SetProviderState",
			"\"registered\"",
			"\"requested\"",
			"\"replied\"",
			"\"matched\"",
		],
	);

	let Workspace = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs",
	);

	Contains_All(
		&Workspace,
		"Track Workspace.rs",
		&[
			"\"registerCanonicalUriProvider\"",
			"\"unregisterCanonicalUriProvider\"",
			"\"registerEditSessionIdentityProvider\"",
			"RegisterCanonicalUriProvider(",
			"UnregisterCanonicalUriProvider(",
			"RegisterEditSessionIdentityProvider(",
			"UnregisterEditSessionIdentityProvider(",
		],
	);

	let WindowProvider =
		Read("Configuration/Source/Environment/WindowProvider.rs");

	Contains_All(
		&WindowProvider,
		"WindowProvider.rs",
		&[
			"EmitQuickPickHide",
			"EmitInputBoxHide",
			"QuickPickHide.AsStr()",
			"InputBoxHide.AsStr()",
			"\"visible\".to_string(), json!(false)",
			"\"dispose\".to_string()",
			"HideQuickInput",
			"DisposeQuickInput",
		],
	);

	let LanguageModels = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadLanguageModels.rs",
	);

	Contains_All(
		&LanguageModels,
		"MainThreadLanguageModels.rs",
		&[
			"\"startAiSettingsSearch\"",
			"\"cancel\"",
			"\"searchId\"",
			"CancelSettingsSearch(",
			"IsSettingsSearchCancelled(",
			"CancelledSettingsSearches",
			"\"cancelled\": true",
		],
	);

	let WebviewProvider =
		Read("Configuration/Source/Environment/WebviewProvider.rs");

	Contains_All(
		&WebviewProvider,
		"WebviewProvider.rs",
		&[
			"RegisterWebviewPanelSerializer",
			"Options:Options.clone()",
			"\"options\": Options",
		],
	);

	let TerminalProvider =
		Read("Configuration/Source/Environment/TerminalProvider.rs");

	Contains_All(
		&TerminalProvider,
		"TerminalProvider.rs",
		&[
			"VSCODE_NONCE",
			"shellIntegrationNonce",
			"MarkTerminalProviderPhase",
			"ForgetTerminalProviderPhase",
			"ClearTerminalProviderPhases",
			"TerminalProviderPhasesSnapshot",
		],
	);

	let TerminalScripts = Read("Configuration/Source/Environment/Terminal.rs");

	Contains_All(
		&TerminalScripts,
		"Terminal.rs",
		&["bash.rc", "zsh.zsh", "fish.fish", "powershell.ps1"],
	);

	let Orphan = Read("Configuration/Source/Environment/OrphanProvider.rs");

	Contains_All(
		&Orphan,
		"OrphanProvider.rs",
		&["Clear_On_Reconnect", "ClearTerminalProviderPhases"],
	);

	let ExposeAccessor = Read(
		"../Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts",
	);

	Contains_All(
		&ExposeAccessor,
		"CELExposeAccessor.ts",
		&[
			"ICommentService",
			"Comment: Resolve(InstantiationService, ICommentService)",
			"CommentService: Resolve(InstantiationService, ICommentService)",
			"IWebviewService",
			"Webview: Resolve(InstantiationService, IWebviewService)",
			"WebviewService: Resolve(InstantiationService, IWebviewService)",
		],
	);

	let Comments = Read("../Sky/Source/Function/Sky/Bridge/InstallComments.ts");

	Contains_All(
		&Comments,
		"InstallComments.ts",
		&[
			"__CEL_COMMENTS_SEED__",
			"cel:comments:seed",
			"registerCommentController",
			"updateComments",
			"setCurrentCommentThread",
			"setActiveCommentAndThread",
			"cel:comments:active-thread",
		],
	);

	let TerminalBridge = Read(
		"../Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace.ts",
	);

	Contains_All(
		&TerminalBridge,
		"InstallProgressTerminalWorkSpace.ts",
		&[
			"ShellIntegrationNonces",
			"shellIntegrationNonce",
			"NonceOf",
			"IsTrustedNonce",
			"isTrusted: IsTrustedNonce",
			"registerInternalContributedProfile",
			"InvokeMountainWithRetry",
			"ForgetTerminalState",
		],
	);

	let EditorOperations =
		Read("../Sky/Source/Function/Sky/Bridge/InstallEditorOperations.ts");

	Contains_All(
		&EditorOperations,
		"InstallEditorOperations.ts",
		&[
			"WebviewService",
			"createWebviewElement",
			"changeViewZones",
			"addZone",
			"removeZone",
			"afterLineNumber",
			"heightInLines",
			"enableFindWidget: false",
		],
	);

	let Search = Read("../Sky/Source/Function/Sky/Bridge/InstallSearch.ts");

	Contains_All(
		&Search,
		"InstallSearch.ts",
		&[
			"isCancellationRequested",
			"onCancellationRequested",
			"cancel: true",
			"searchId: SearchID",
			"startAiSettingsSearch",
		],
	);

	let UIRequests =
		Read("../Sky/Source/Function/Sky/Bridge/InstallUIRequests.ts");

	Contains_All(
		&UIRequests,
		"InstallUIRequests.ts",
		&[
			"\"sky://quickpick/hide\"",
			"\"sky://input-box/hide\"",
			"HandleHide",
			"CloseLiveSession",
			"HideSessionIdFrom",
			"LiveSessions.delete",
			"Target?.hide?.",
			"Target?.dispose?.",
		],
	);
}

#[test]
fn Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired()
 {
	let Workspace = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace.rs",
	);

	Contains_All(
		&Workspace,
		"Track Workspace.rs",
		&[
			".get(\"saveAs\")",
			"\"sky://workspace/saveAs\"",
			"let SavedURI = if SaveResult.is_null()",
		],
	);

	let ExposeAccessor = Read(
		"../Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts",
	);

	Contains_All(
		&ExposeAccessor,
		"CELExposeAccessor.ts",
		&[
			"TextFile: Resolve(InstantiationService, ITextFileService)",
			"TextFileService: Resolve(InstantiationService, ITextFileService)",
			"textFileService: Resolve(InstantiationService, ITextFileService)",
			"WorkspaceSymbolProviderRegistry: WorkspaceSymbolProviderRegistry,",
		],
	);

	let EditorAndOutput =
		Read("../Sky/Source/Function/Sky/Bridge/InstallEditorAndOutput.ts");

	Contains_All(
		&EditorAndOutput,
		"InstallEditorAndOutput.ts",
		&[
			"ExtractSaveURIArg",
			"ResolveSaveResource",
			"Services?.TextFileService ??",
			"TextFileService.save(Resource, {",
			"TextFileService.saveAs(Resource)",
		],
	);

	let MainThreadEditors = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadEditors.rs",
	);

	Contains_All(
		&MainThreadEditors,
		"MainThreadEditors.rs",
		&[
			"\"sky://editor/tab-close\"",
			"\"sky://editor/tab-group-close\"",
			"\"tabIds\": Requested",
			"\"tabs\": CloseEntries",
			"\"groupIds\": Requested",
			"\"groups\": CloseGroups",
			"\"preserveFocus\": PreserveFocus",
		],
	);

	let EditorOperations =
		Read("../Sky/Source/Function/Sky/Bridge/InstallEditorOperations.ts");

	Contains_All(
		&EditorOperations,
		"InstallEditorOperations.ts",
		&[
			"await Register(\"sky://editor/tab-close\"",
			"await Register(\"sky://editor/tab-group-close\"",
			"ResolveEditorGroups",
			"closeEditors(Editors, Options)",
			"closeAllEditors()",
			"EditorGroups.removeGroup(Group)",
			"const TabInputKind = {",
			"const DescribeTabInput =",
			"input: DescribeTabInput(E, URI)",
			"kind: TabInputKind.TextMerge",
			"kind: TabInputKind.NotebookInput",
			"kind: TabInputKind.Unknown",
		],
	);

	let DispatchMatch =
		Read("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&[
			"Input:Option<Value>",
			"Dto[\"input\"] = Input.clone()",
			"NormalizedTab[\"input\"] = Input.clone()",
			"Entry[\"input\"] = Input.clone()",
			"fn tab_snapshot_dto_preserves_input_descriptor()",
			"\"sky:comments:snapshot\"",
			"CommentsSnapshot(",
		],
	);

	let EditorFlow = Read("../Cocoon/Source/Protocol/EditorFlow.ts");

	Contains_All(
		&EditorFlow,
		"EditorFlow.ts",
		&[
			"const TabInputKind = {",
			"function NormalizeTabInput(",
			"case TabInputKind.NotebookInput:",
			"case TabInputKind.NotebookDiff:",
			"case TabInputKind.TextDiff:",
			"case TabInputKind.MultiDiffEditor:",
			"kind: TabInputKind.Unknown",
			"RawInput !== undefined",
		],
	);

	let LanguageFeatures =
		Read("../Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts");

	Contains_All(
		&LanguageFeatures,
		"InstallLanguageFeatures.ts",
		&[
			"const WorkspaceSymbolRegistry =",
			"RegisterProvider(WorkspaceSymbolRegistry, WorkspaceSymbolProvider);",
			"Registry.register(Provider);",
		],
	);

	let Services = Read("../Sky/Source/Function/Sky/Bridge/Services.d.ts");

	Contains_All(
		&Services,
		"Services.d.ts",
		&[
			"WorkspaceSymbolProviderRegistry?: CelWorkspaceSymbolProviderRegistryLike;",
		],
	);

	let CommentsProvider =
		Read("Configuration/Source/Environment/CommentsProvider.rs");

	Contains_All(
		&CommentsProvider,
		"CommentsProvider.rs",
		&[
			"pub fn CommentsSnapshot",
			"\"activeThread\": ActiveThread",
			"\"controllers\": Controllers",
			"\"threads\": Threads",
			"CommentingRanges",
		],
	);

	let Comments = Read("../Sky/Source/Function/Sky/Bridge/InstallComments.ts");

	Contains_All(
		&Comments,
		"InstallComments.ts",
		&[
			"\"sky:comments:snapshot\"",
			"const FetchSnapshot =",
			"ApplySeed(Answer, true)",
			"await FetchSnapshot();",
			"\"cel:services-ready\"",
			"\"cel:comments:refresh\"",
		],
	);

	let MainThreadNotebooks = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadNotebooks.rs",
	);

	Contains_All(
		&MainThreadNotebooks,
		"MainThreadNotebooks.rs",
		&[
			"fn EmitNotebookEditorProperties",
			"\"sky://notebook/editor-properties-changed\"",
			"fn EmitNotebookDocumentChanged",
			"\"sky://notebook/document-changed\"",
			"\"rawEvents\": RawEvents",
			"\"versionId\"",
		],
	);

	let Notebooks =
		Read("../Sky/Source/Function/Sky/Bridge/InstallNotebooks.ts");

	Contains_All(
		&Notebooks,
		"InstallNotebooks.ts",
		&[
			"\"sky://notebook/editor-properties-changed\"",
			"\"sky://notebook/document-changed\"",
			"ForwardEditorProperties",
			"ExtHostNotebookEditors$acceptEditorPropertiesChanged",
			"ExtHostNotebookEditors$acceptEditorViewColumns",
			"ExtHostNotebookDocuments$acceptModelChanged",
		],
	);

	let Reverse = Read("../Cocoon/Source/Protocol/Reverse.ts");

	Contains_All(
		&Reverse,
		"Reverse.ts",
		&[
			"NormalizeNotebookChangeEvents",
			"NotebookDocumentChangeRoute",
			"\"ExtHostNotebookDocuments$acceptModelChanged\"",
			"NormalizeNotebookItem(Item)",
			"WrapSerializable({",
			"const IconPair =",
			"(\"light\" in Item.icon || \"dark\" in Item.icon)",
			"iconDark: IconDark.length > 0 ? IconDark : undefined,",
		],
	);

	let TreeView = Read("../Sky/Source/Function/Sky/Bridge/InstallTreeView.ts");

	Contains_All(
		&TreeView,
		"InstallTreeView.ts",
		&[
			"const IconDarkName =",
			"const DarkIcon = ResolveIcon(IconDarkName);",
			"dark: DarkIcon.Components,",
			"light: LightIcon.Components,",
			"icon: IconComponents,",
			"iconDark: DarkIcon.Components,",
			"iconDarkName: IconDarkName,",
		],
	);

	let Search = Read("Configuration/Source/Environment/SearchProvider.rs");

	Contains_All(
		&Search,
		"SearchProvider.rs",
		&[
			"Pagination is applied after the deterministic resource sort below.",
			"FinalMatches.sort_by(|Left, Right| Left.resource.cmp(&Right.resource));",
			".skip(Offset).take(MaxResults)",
		],
	);

	let Keybinding =
		Read("Configuration/Source/Environment/KeybindingProvider.rs");

	Contains_All(
		&Keybinding,
		"KeybindingProvider.rs",
		&[
			"serde_json::from_slice::<Vec<Value>>(&Content)",
			"SkippedEntries += 1;",
			"skipping malformed entry in",
			"\"keybindings-malformed-entries\"",
			"\"keybindings-malformed\"",
			"UserKeybindingsPath.with_extension(\"json.bak\")",
		],
	);

	let Synchronization =
		Read("Configuration/Source/Environment/SynchronizationProvider.rs");

	Contains_All(
		&Synchronization,
		"SynchronizationProvider.rs",
		&[
			"PushUserData expects a JSON object payload",
			"\"updatedAt\": crate::ExtensionManagement::Gallery::Now_Seconds(),",
			"sync snapshot {} has a missing or invalid updatedAt field",
			"sync snapshot {} has no object data field",
			"MaxSnapshotBytes",
			"tokio::fs::rename(&Staging, &Target).await",
		],
	);

	let DebugProvider =
		Read("Configuration/Source/Environment/DebugProvider.rs");

	Contains_All(
		&DebugProvider,
		"DebugProvider.rs",
		&[
			"pub(crate) async fn ObserveDapMessage(",
			"ResolveDapResponse(&Environment.ApplicationState, Message);",
		],
	);

	let SpawnAdapter = Read(
		"Configuration/Source/Environment/DebugProvider/SpawnExecutableAdapter.rs",
	);

	Contains_All(
		&SpawnAdapter,
		"SpawnExecutableAdapter.rs",
		&["ObserveDapMessage(&StdoutEnvironment, &StdoutSessionID, &Parsed)"],
	);

	let ServerAdapter = Read(
		"Configuration/Source/Environment/DebugProvider/ConnectServerAdapter.rs",
	);

	Contains_All(
		&ServerAdapter,
		"ConnectServerAdapter.rs",
		&["ObserveDapMessage(&ReaderEnvironment, &ReaderSessionID, &Parsed)"],
	);

	let PipeAdapter = Read(
		"Configuration/Source/Environment/DebugProvider/ConnectPipeServerAdapter.rs",
	);

	Contains_All(
		&PipeAdapter,
		"ConnectPipeServerAdapter.rs",
		&[
			"ObserveDapMessage(",
			"&PipeReaderEnvironment",
			"&PipeReaderSessionID",
		],
	);

	let CommonWebview =
		Read("../Common/Configuration/Source/Webview/Provider.rs");

	Contains_All(
		&CommonWebview,
		"Common Webview/Provider.rs",
		&["async fn RegisterWebviewPanelSerializer(", "Options:Option<Value>,"],
	);

	let WebviewProvider =
		Read("Configuration/Source/Environment/WebviewProvider.rs");

	Contains_All(
		&WebviewProvider,
		"WebviewProvider.rs",
		&[
			"async fn RegisterWebviewPanelSerializer(",
			"Options:Option<Value>,",
			"Options:Options.clone(),",
			"\"options\": Options",
		],
	);

	let Localization =
		Read("Configuration/Source/Environment/LocalizationProvider.rs");

	Contains_All(
		&Localization,
		"LocalizationProvider.rs",
		&[
			"fn SubstituteArgs(Template:&str, Args:&[String]) -> String {",
			"Inner.bytes().all(|Byte| Byte.is_ascii_digit())",
			"if let Some(Argument) = Args.get(Position)",
			"Result.push_str(Argument);",
			"Ok(SubstituteArgs(Template, &Args))",
		],
	);

	let UserInterface =
		Read("Configuration/Source/Environment/UserInterfaceProvider.rs");

	Contains_All(
		&UserInterface,
		"UserInterfaceProvider.rs",
		&[
			"\"Open dialog returned a non-path result\"",
			"\"Save dialog returned a non-path result\"",
			"match Picked.into_path()",
		],
	);

	let AirUpdate =
		Read("../Air/Configuration/Source/Updates/UpdateManager.rs");

	Contains_All(
		&AirUpdate,
		"Air UpdateManager.rs",
		&[
			"async fn VerifySignature(",
			"LAND_UPDATE_PUBLIC_KEY",
			"refusing to verify a signed update",
			"ring::signature::UnparsedPublicKey::new",
			"&ring::signature::ED25519",
			"Update signature did not verify for {:?}",
		],
	);
}

#[test]
fn SCM_Terminal_Search_FileSystem_FileWatcher_Git_Are_Wired() {
	let SCM =
		Read("Configuration/Source/Track/Effect/CreateEffectForRequest/SCM.rs");

	Contains_All(
		&SCM,
		"Track SCM.rs",
		&[
			"\"$scm:createSourceControl\"",
			"\"$scm:registerSourceControl\"",
			"\"$scm:registerGroups\"",
			"\"$scm:setInputBoxValue\"",
			"\"$scm:onInputBoxValueChange\"",
			"\"$scm:setSelectedSourceControl\"",
			"\"$scm:executeResourceCommand\"",
			"\"$scm:onDidChangeHistoryProviderCurrentHistoryItemRefs\"",
			"\"$scm:onDidChangeHistoryProviderHistoryItemRefs\"",
			"\"$scm:onDidChangeArtifacts\"",
			"\"$scm:registerQuickDiffProvider\"",
			"\"$scm:createSourceControlDiffInformation\"",
			"\"sky://editor/diff\"",
			"\"git.openChange\"",
			"\"git.openFile\"",
			"SkyRequest(Environment, \"sky://scm/command\", Payload).await",
		],
	);

	let SCMProvider = Read(
		"Configuration/Source/Environment/SourceControlManagementProvider.rs",
	);

	Contains_All(
		&SCMProvider,
		"SourceControlManagementProvider.rs",
		&[
			"async fn CreateSourceControl(",
			"async fn UpdateSourceControlGroup(",
			"async fn RegisterInputBox(",
			"async fn RegisterQuickDiffProvider(",
			"pub(crate) async fn OnInputBoxValueChange(",
			"pub(crate) async fn SetSelectedSourceControl(",
			"pub(crate) async fn ExecuteResourceCommand(",
			"StoreInputBoxValue",
			"StoreInputBoxPlaceholder",
			"StoreInputBoxEnablement",
			"StoreInputBoxVisibility",
		],
	);

	let DispatchMatch =
		Read("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs");

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs SCM arm",
		&[
			"use Common::SourceControlManagement::Provider::Trait as _;",
			".GetSourceControls()",
		],
	);

	let Terminal = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Terminal.rs",
	);

	Contains_All(
		&Terminal,
		"Track Terminal.rs",
		&[
			"\"$terminal:create\"",
			"\"Terminal.CreateTerminal\"",
			"\"Terminal.Resize\"",
			"\"Terminal.GetProcessId\"",
			"\"Terminal.GetProviders\"",
			"\"Terminal.RegisterProfileProvider\"",
			"\"Terminal.ProvideLinks\"",
			"\"Terminal.ProvideTerminalCompletions\"",
			"\"Terminal.ProvideTerminalQuickFixes\"",
			"\"Terminal.CreateContributedProfileTerminal\"",
			"\"Terminal.SetEnvironmentVariableCollection\"",
			"\"$terminal:sendProcessData\"",
			"\"sendProcessExit\"",
			"fn ProviderIDOf(",
			"fn TerminalIDOf(",
		],
	);

	assert!(
		!Terminal.contains("ProviderIDParamOf"),
		"the duplicate provider-id parser is gone"
	);

	let TerminalProvider =
		Read("Configuration/Source/Environment/TerminalProvider.rs");

	Contains_All(
		&TerminalProvider,
		"TerminalProvider.rs",
		&[
			"ResolveTerminalProfiles",
			"VSCODE_NONCE",
			"shellIntegrationNonce",
			"ExtensionTerminalMap",
			"GetTerminalProcessID",
			"RegisterTerminalProfileProvider",
			"SendDefaultProfileAtInit",
		],
	);

	let TerminalRouter = Read(
		"Configuration/Source/IPC/WindServiceHandlers/Terminal/TerminalRouter.rs",
	);

	Contains_All(
		&TerminalRouter,
		"TerminalRouter.rs",
		&[
			"Terminal_Create",
			"Local_Pty_Create_Process",
			"Local_Pty_Get_Profiles",
			"Local_Pty_Set_Shell_Integration_Active",
			"Local_Pty_Shell_Execution_Start",
			"Local_Pty_Install_Auto_Reply",
		],
	);

	let Search = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Search.rs",
	);

	Contains_All(
		&Search,
		"Track Search.rs",
		&[
			"\"findFiles\"",
			"\"findTextInFiles\"",
			"\"Search.TextSearch\"",
			"\"handleFileMatch\"",
			"\"handleTextMatch\"",
			"\"handleKeywordResult\"",
			"\"registerFileSearchProvider\"",
			"\"registerTextSearchProvider\"",
			"\"registerAITextSearchProvider\"",
			"RecordSearchBatch",
			"FindFilesInWorkSpace",
			"\"sky://search/progress\"",
		],
	);

	let SearchProvider =
		Read("Configuration/Source/Environment/SearchProvider.rs");

	Contains_All(
		&SearchProvider,
		"SearchProvider.rs",
		&[
			"async fn TextSearch(",
			"pub(crate) fn PruneSearchProviders(",
			"FileSearchProviders",
			"TextSearchProviders",
			"AITextSearchProviders",
		],
	);

	let SearchRouter = Read(
		"Configuration/Source/IPC/WindServiceHandlers/Search/SearchRouter.rs",
	);

	Contains_All(
		&SearchRouter,
		"SearchRouter.rs",
		&[
			"Search_Find_In_Files",
			"Search_Find_Files",
			"Search_Cancel",
			"Search_Clear_Cache",
		],
	);

	let Unregister = Read(
		"Configuration/Source/RPC/CocoonService/GenericRequest/FileSystem/UnregisterProvider.rs",
	);

	Contains_All(
		&Unregister,
		"UnregisterProvider.rs",
		&[
			"crate::Environment::SearchProvider::PruneSearchProviders(",
			"Handle,",
			"&Scheme,",
		],
	);

	let FileSystem = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/FileSystem.rs",
	);

	Contains_All(
		&FileSystem,
		"Track FileSystem.rs",
		&[
			"\"FileSystem.ReadFile\"",
			"\"FileSystem.WriteFile\"",
			"\"FileSystem.ReadDirectory\"",
			"\"FileSystem.Stat\"",
			"\"FileSystem.CreateDirectory\"",
			"\"FileSystem.Delete\"",
			"\"FileSystem.Rename\"",
			"\"FileSystem.Copy\"",
			"\"ensureActivation\"",
			"\"onFileSystemChange\"",
			"fn LocalPathOf(",
			"EmitProviderFileEvents",
			"\"sky://vfs/fileChange\"",
		],
	);

	let FileSystemProvider =
		Read("Configuration/Source/Environment/FileSystemProvider.rs");

	Contains_All(
		&FileSystemProvider,
		"FileSystemProvider.rs",
		&[
			"impl Reader::Trait for MountainEnvironment",
			"impl Writer::Trait for MountainEnvironment",
			"impl FileSystem::Provider::Trait for MountainEnvironment",
			"fn ResolveSchemePair(",
			"fn UrlScheme(",
			"Bridge::ReadFile",
			"Bridge::WriteFile",
			"Bridge::Rename",
			"Bridge::Copy",
		],
	);

	let Bridge =
		Read("Configuration/Source/Environment/FileSystemProvider/Bridge.rs");

	Contains_All(
		&Bridge,
		"Bridge.rs",
		&[
			"pub async fn Watch(",
			"pub async fn Unwatch(",
			"\"fs.readFile\"",
			"\"fs.writeFile\"",
			"\"fs.stat\"",
		],
	);

	let FileWatcher = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/FileWatcher.rs",
	);

	Contains_All(
		&FileWatcher,
		"Track FileWatcher.rs",
		&[
			"\"FileWatcher.Watch\"",
			"\"FileWatcher.Unwatch\"",
			"\"FileWatcher.WatchStatus\"",
			"\"FileWatcher.Register\"",
			"\"FileWatcher.Unregister\"",
			"\"watch\"",
			"\"unwatch\"",
			"EmitProviderFileEvents",
			"\"$onFileEvent\"",
			"Bridge::Watch",
			"Bridge::Unwatch",
			"WatchFilterOf",
		],
	);

	assert!(
		!FileWatcher.contains("fn ResourceOf("),
		"the duplicate resource-string helper is gone"
	);

	let NativeWatch = Read(
		"Configuration/Source/IPC/WindServiceHandlers/FileSystem/Native/FileWatch.rs",
	);

	Contains_All(
		&NativeWatch,
		"FileWatch.rs",
		&[
			"WatchHandleSequence",
			"HasSessionShape",
			"\"file:watch: missing resource\"",
		],
	);

	let Git =
		Read("Configuration/Source/Track/Effect/CreateEffectForRequest/Git.rs");

	Contains_All(
		&Git,
		"Track Git.rs",
		&[
			"\"$gitExec\"",
			"Duration::from_secs(30)",
			"\"exitCode\": ExitCode",
			"\"stdout\": Stdout",
			"\"stderr\": Stderr",
		],
	);
}

#[test]
fn MainThread_Families_Share_Utilities_And_Drop_Dead_Fallback_Arms() {
	let Utilities = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/Utilities.rs",
	);

	Contains_All(
		&Utilities,
		"MainThread/Utilities.rs",
		&[
			"pub fn KeyText(",
			"pub fn KeyAt(",
			"pub fn ValueAt(",
			"pub fn NowMillis(",
			"pub fn HandleValue(",
			"pub async fn ReverseRequest(",
		],
	);

	for Name in [
		"MainThreadChat.rs",
		"MainThreadLanguageModels.rs",
		"MainThreadNotebooks.rs",
		"MainThreadTesting.rs",
		"MainThreadServices.rs",
	] {
		let Source = Read(&format!(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/{Name}"
		));

		assert!(
			Source.contains("use super::Utilities::"),
			"{Name}: imports the shared MainThread helpers"
		);

		for Helper in
			["fn KeyText(", "fn KeyAt(", "fn ValueAt(", "fn NowMillis("]
		{
			assert!(
				!Source.contains(Helper),
				"{Name}: local {Helper} duplicate must be gone"
			);
		}
	}

	let Chat = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadChat.rs",
	);

	assert!(!Chat.contains("fn HandleValue("));

	let Testing = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadTesting.rs",
	);

	assert!(!Testing.contains("fn RunStatusFromResults("));

	assert!(Testing.contains("RunStatusFromResults,"));

	let TestProvider = Read("Configuration/Source/Environment/TestProvider.rs");

	assert!(TestProvider.contains("pub fn RunStatusFromResults("));

	let Services = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices.rs",
	);

	assert!(!Services.contains("fn EmitCommentsChanged("));

	assert!(
		Services.contains("Environment::CommentsProvider::EmitCommentsChanged")
	);

	let Auth = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication.rs",
	);

	assert!(!Auth.contains("fn SessionKey("));

	assert!(Auth.contains("Environment::AuthenticationProvider::SessionKey"));

	let AuthProvider =
		Read("Configuration/Source/Environment/AuthenticationProvider.rs");

	assert!(AuthProvider.contains("pub(crate) fn SessionKey("));

	let MainThread = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread.rs",
	);

	for Owned in [
		"\"registerAgent\"",
		"\"tryCreateNotebook\"",
		"\"registerTestController\"",
		"\"registerLanguageModelProvider\"",
		"\"registerCommentController\"",
		"\"updateCommentThread\"",
		"\"publishTestRunProfile\"",
		"\"registerNotebookSerializer\"",
		"\"provideCustomAgents\"",
	] {
		assert!(
			!MainThread.contains(Owned),
			"MainThread.rs: family-owned arm {Owned} must not be duplicated"
		);
	}
}

#[test]
fn SemanticTokens_LegacyAudit_HostStubs_Are_Wired() {
	let Full = Read(
		"Configuration/Source/Environment/LanguageFeatureProvider/FeatureMethods/ProvideSemanticTokensFull.rs",
	);

	Contains_All(
		&Full,
		"ProvideSemanticTokensFull.rs",
		&[
			"previous_result_id:Option<String>",
			"json!(Text)",
			"json!(0)",
			"$provideDocumentSemanticTokens(handle, resource, previousResultId:",
		],
	);

	let Range = Read(
		"Configuration/Source/Environment/LanguageFeatureProvider/FeatureMethods/ProvideDocumentRangeSemanticTokens.rs",
	);

	Contains_All(
		&Range,
		"ProvideDocumentRangeSemanticTokens.rs",
		&[
			"previous_result_id:Option<String>",
			"let _ = previous_result_id;",
			"super::Wire::Range(&range_dto)",
			"$provideDocumentRangeSemanticTokens(handle, resource, range, token)",
		],
	);

	let Ipc =
		Read("Configuration/Source/IPC/WindServiceHandlers/LanguageFeatures.rs");

	Contains_All(
		&Ipc,
		"LanguageFeatures.rs",
		&[
			"fn PreviousResultIdOf(",
			"\"language:provideSemanticTokens\"",
			"\"language:provideDocumentRangeSemanticTokens\"",
		],
	);

	let Provider =
		Read("Configuration/Source/Environment/LanguageFeatureProvider.rs");

	assert!(
		Provider.contains("PreviousResultId:Option<String>"),
		"LanguageFeatureProvider trait forwards previous_result_id"
	);

	let Reverse = Read("../Cocoon/Source/Protocol/Reverse.ts");

	Contains_All(
		&Reverse,
		"Cocoon/Protocol/Reverse.ts",
		&[
			"function SemanticTokenPreviousResultOf(",
			"// ===== Semantic-token previousResultId coercion (append-only) =====",
			"const SemanticTokenRoutes: Record<string, ReverseRoute> = {",
			"SemanticTokenPreviousResultOf(Args[2])",
		],
	);

	let SkyLanguageFeatures =
		Read("../Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts");

	Contains_All(
		&SkyLanguageFeatures,
		"Sky/InstallLanguageFeatures.ts",
		&[
			"previousResultId: Previous.raw",
			"SemanticTokenRangePositions",
			"PreviousSemanticResultOf",
		],
	);

	let CocoonService = Read("Configuration/Source/RPC/CocoonService.rs");

	Contains_All(
		&CocoonService,
		"RPC/CocoonService.rs",
		&[
			"## Legacy typed handler families",
			"only the four generic RPCs above",
			"every remaining catalog row has a live emitter",
		],
	);

	let ExecuteTask =
		Read("Configuration/Source/RPC/CocoonService/Task/ExecuteTask.rs");

	Contains_All(
		&ExecuteTask,
		"RPC/CocoonService/Task/ExecuteTask.rs",
		&["## Legacy", "Unreachable typed gRPC handler"],
	);

	let TasksProvider = Read("Configuration/Source/Environment/TasksProvider.rs");

	assert!(
		TasksProvider.contains("channels were removed from the `SkyEvent` table"),
		"TasksProvider documents the dead task channels"
	);

	let Depth = Read("Test/Depth.rs");

	assert!(
		Depth.contains("legacy typed gRPC"),
		"Depth test documents that ProvideCodeActions is not a typed gRPC handler"
	);

	for (File, Marker) in [
		(
			"Configuration/Source/IPC/WindServiceHandlers/V8InspectProfiling.rs",
			"Does not sample V8 CPU",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/ProcessTunnel.rs",
			"Does not open or manage a network tunnel",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/RemoteTunnel.rs",
			"Does not connect to any tunnel service",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/MCP.rs",
			"Installed servers are process-local",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/UserDataProfiles.rs",
			"Profiles are process-local",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/LanguagePacks.rs",
			"Does not download, install or resolve language packs",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/UI/ThemesList.rs",
			"Does not include themes contributed by installed extensions",
		),
	] {
		let Stub = Read(File);

		assert!(
			Stub.contains("## Limits") && Stub.contains(Marker),
			"{File}: host stub must document its Limits"
		);
	}

	let Relay = Read("../Cocoon/Source/Protocol/Relay.ts");

	Contains_All(
		&Relay,
		"Cocoon/Protocol/Relay.ts",
		&[
			"until their 120 s timeout resolves them as",
			"cancelled",
		],
	);

	let LanguageModels = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadLanguageModels.rs",
	);

	Contains_All(
		&LanguageModels,
		"MainThreadLanguageModels.rs",
		&[
			"async fn ReverseRequestCancellable(",
			"Vine::Client::SendRequest::Cancellable::Fn(",
			"fn CancelSettingsSearch(",
			"fn ForgetSettingsSearchCancellation(",
		],
	);

	let LanguageModelProvider =
		Read("Configuration/Source/Environment/LanguageModelProvider.rs");

	Contains_All(
		&LanguageModelProvider,
		"LanguageModelProvider.rs",
		&[
			"links to the in-flight",
			"through Vine's cancellable send",
		],
	);

	let Notebooks = Read(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadNotebooks.rs",
	);

	Contains_All(
		&Notebooks,
		"MainThreadNotebooks.rs",
		&[
			"editType` 3 (`executionState`)",
			"\"executionSummary\".to_string()",
			"\"synthetic\": true",
			"A `createExecution` may arrive for a notebook the workbench",
		],
	);

	let Bootstrap = Read("Configuration/Source/Command/Bootstrap.rs");

	assert!(
		Bootstrap.contains("former native explorer")
			&& !Bootstrap.contains("FileExplorerViewProvider"),
		"Bootstrap: the native explorer provider registration is removed"
	);

	for File in [
		"Configuration/Source/RPC/SCM.rs",
		"Configuration/Source/RPC/Processes.rs",
		"Configuration/Source/RPC/Debug.rs",
		"Configuration/Source/RPC/Commands/CommandValidation.rs",
	] {
		let Placeholder = Read(File);

		assert!(
			Placeholder.contains("Legacy/unreachable"),
			"{File}: placeholder RPC module is marked legacy"
		);
	}
}
