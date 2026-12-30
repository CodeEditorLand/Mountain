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
//! - `Debug_And_Task_IPC_Routes_Delegate_To_Providers`: `DispatchMatch.rs`
//!   delegates `debug:*`/`debug.*` to `WindServiceHandlers::Debug::route` and
//!   `tasks:*`/`tasks.*` to `Track/.../Task::RouteCommand`; the Debug router
//!   handles the Grove dot registrations, active-session/console/stack and
//!   source-URI queries, and breakpoints through `Debug::Trait`; the Task
//!   router claims the native IPC task commands.
//! - `Comments_Trait_Callers_Reach_Reverse_Senders`: `CommentsProvider.rs`
//!   defines the comment reverse senders (`SendCreateCommentThreadTemplate`,
//!   `SendUpdateCommentThreadTemplate`, `SendDeleteCommentThread`,
//!   `SendSetActiveComment`); the refused MainThread comment arms are gone from
//!   `MainThreadServices` because stock `MainThreadComments` owns ext-host
//!   comments.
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
//!   `resourceUrlTemplate` and refuses unsafe asset paths; the document-diff
//!   LCS/coarse/moves helpers stay in `MainThreadServices/Support` and stock
//!   `MainThreadWorkspace` owns the `computeDocumentDiff` wire method (the
//!   refused MainThread arm is gone).
//! - `Canonical_URI_EditSession_Terminal_Comments_QuickInput_Are_Wired`:
//!   `WorkspaceProvider.rs` sends `ExtHostWorkspace$provideCanonicalUri` and
//!   the three edit-session-identity routes with `registered -> requested ->
//!   replied/matched` provider state; `Track/.../Workspace.rs` stores/removes
//!   `CanonicalURIProviders`/`EditSessionIdentityProviders`; `WindowProvider`
//!   emits `sky://quickpick/hide`/`sky://input-box/hide`;
//!   `MainThreadLanguageModels.rs` cancels a settings search by `searchID`;
//!   `WebviewProvider.rs` stores and emits the forwarded serializer options;
//!   `TerminalProvider.rs`/`Terminal.rs` inject the shell-integration scripts
//!   and `VSCODE_NONCE`, and `OrphanProvider::Clear_On_Reconnect` clears the
//!   phase rows; Rest `CELExposeAccessor.ts` exposes `ICommentService` and
//!   `IWebviewService`; Sky `InstallComments` seeds/forwards the active thread,
//!   `InstallProgressTerminalWorkSpace` verifies the nonce,
//!   `InstallEditorOperations` paints insets, Rest's `MountainSearchService`
//!   owns file-scheme search cancellation and `InstallUIRequests` handles the
//!   hide channels.
//! - `Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired`:
//!   `Workspace.rs`/`InstallEditorAndOutput.ts`/`CELExposeAccessor.ts` target
//!   `ITextFileService.save`/`saveAs` for `workspace.save(uri)`/`saveAs(uri)`;
//!   `InstallEditorOperations.ts` listens for `sky://editor/tab-close`/
//!   `sky://editor/tab-group-close` and closes through `EditorGroups`; the
//!   refused MainThreadEditors tab-close arms are gone; `DispatchMatch.rs`
//!   preserves Sky's tab `input`
//!   descriptor and `EditorFlow.ts` maps `TabInputKind`;
//!   `CommentsProvider.rs` builds `CommentsSnapshot` and `DispatchMatch.rs`
//!   answers `sky:comments:snapshot`; `InstallNotebooks.ts` keeps the three live
//!   notebook lifecycle channels (opened/closed/cell-status-bar) and the dead
//!   editor-properties/document-changed/kernel rows are gone; `Reverse.ts`
//!   preserves `{ light, dark }` tree icons and
//!   `InstallTreeView.ts` emits the pair; `SearchProvider.rs` sorts before
//!   paginating; `KeybindingProvider.rs` recovers malformed entries per
//!   entry; `SynchronizationProvider.rs` validates the `updatedAt`/`data`
//!   envelope; `DebugProvider.rs` and the three adapter readers route DAP
//!   messages through `ObserveDAPMessage`; `Webview/Provider.rs` accepts
//!   serializer `Options` and `WebviewProvider.rs` stores/emits them;
//!   `LocalizationProvider.rs` and `Common::Localization::Resolver` substitute
//!   `{0}`/`{1}` placeholders in one pass; `UserInterfaceProvider.rs` refuses
//!   non-path dialog results; and
//!   `Air/Updates/UpdateManager.rs` verifies Ed25519 signatures fail-closed.
//! - `SCM_Terminal_Search_FileSystem_FileWatcher_Git_Are_Wired`: source gate
//!   over the Track `Terminal`/`Search`/`FileSystem`/`FileWatcher`/`Git`
//!   domains, their Environment providers and the Wind service handlers: SCM is
//!   stock-renderer owned (`MainThreadSCM`), so no Mountain SCM mirror arms or
//!   provider state remain; terminal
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
//!   gate over `MainThread/Utilities.rs`, the live family helper trees
//!   (testing cancel, language-model AI settings search, notebook/editor/service
//!   helpers), `MainThread.rs`, `TestProvider.rs` and
//!   `AuthenticationProvider.rs`: the shared handle/argument/clock/reverse
//!   helpers live once in `Utilities`; only `cancelExtensionTestRun` and
//!   `startAISettingsSearch` remain as MainThread family arms; every refused
//!   family arm and the chat family are gone; `MainThread.rs` no longer
//!   duplicates family-owned arms.
//! - `SemanticTokens_LegacyAudit_HostStubs_Are_Wired`: source gate over the
//!   semantic-token, legacy-audit and host-stub edits:
//!   `ProvideSemanticTokensFull`/`ProvideDocumentRangeSemanticTokens` and the
//!   IPC `LanguageFeatures` handler thread `previousResultId` (full forwards
//!   it, range keeps it as cache bookkeeping because the compiled extHost range
//!   method takes none), `Cocoon/Protocol/Reverse.ts` re-states both semantic
//!   token routes with the string-to-adapter-id coercion, and Sky's
//!   `InstallLanguageFeatures` caches the handle-scoped result id; the legacy
//!   typed gRPC handler families are marked `## Legacy` with the contract and
//!   `TasksProvider` provenance corrected; the Tauri host stubs document their
//!   `## Limits`; `Cocoon/Protocol/Relay.ts` documents the 120 s quick-open
//!   waiter fallback; AI settings-search cancellation reaches the in-flight
//!   `$startSearch` request; `MainThreadNotebooks` keeps only the live helper
//!   set (notify/hydrate/save/close) and the deleted execution-projection
//!   tokens stay absent; the native explorer provider is gone; and the removed
//!   placeholder RPC modules stay absent.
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

#[path = "Depth/Configuration.rs"]
pub mod Configuration;

#[path = "Depth/Environment.rs"]
pub mod Environment;

#[path = "Depth/IPC.rs"]
pub mod IPC;

#[path = "Depth/Track.rs"]
pub mod Track;

#[path = "Depth/Wiring.rs"]
pub mod Wiring;

#[path = "Depth/Support.rs"]
mod Support;
