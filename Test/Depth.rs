//! # LibraryMountain::Test::Depth: static gates for the wave-9 depth features
//!
//! ## Contract
//!
//! - `Configuration_SetValue_Writes_Nested_Leaves_And_Refuses_Empty`: drives
//!   the public `MergedConfigurationStateDTO::SetValue`/`GetValue` contract:
//!   `a.b` stores the leaf under its parent object, a scalar intermediate is
//!   replaced by an object, and an empty path is refused.
//! - `Configuration_State_Keeps_Global_And_Memory_Layers`: drives the public
//!   `ConfigurationState::State`: `SetGlobalValue("a.b")` nests under `a`,
//!   the in-memory layer round-trips, and a too-deep path leaves the global
//!   tree unchanged.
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
//! - `Comments_Trait_Callers_Reach_Reverse_Senders`: `MainThreadServices.rs`
//!   calls `SendCreateCommentThreadTemplate`, `SendUpdateCommentThreadTemplate`,
//!   `SendDeleteCommentThread` and `SendSetActiveComment` from the comment
//!   actions; `CommentsProvider.rs` defines those senders.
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
//!   `NotebookProvider.rs` forwards them to `ExtHostNotebook$searchInNotebooks`,
//!   `ExtHostNotebookKernels$executeCells` and `$cancelCells`.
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
//! - `Wave11_Update_AutoReply_Gallery_And_DocumentDiff_Are_Wired`:
//!   `TerminalRouter.rs` accepts the object and positional
//!   `localPty:installAutoReply` shapes with `useCustomAnswer` and protects a
//!   custom rule from a default overwrite; `GalleryManifest.rs` serves
//!   `getReadme`/`getChangelog`/`getAsset`/`getAssetUri` through
//!   `resourceUrlTemplate` and refuses unsafe asset paths; and
//!   `MainThreadServices.rs`'s `computeDocumentDiff` answers the full
//!   `{ changes, identical, moves, quitEarly }` DTO with inner ranges and the
//!   LCS/coarse fallback helpers.
//! - `Wave12_Canonical_Uri_EditSession_Terminal_Comments_QuickInput_Are_Wired`:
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
//! - `Wave13_Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired`:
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
//!
//! ## Limits
//!
//! - The source gates read the checked-in Rust/TypeScript files with
//!   `std::fs`; they prove the wiring markers exist, not that every runtime
//!   path executes end to end. The two configuration gates call the public
//!   Rust API directly.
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

	Dto.SetValue("editor.fontSize", json!(16))
		.expect("set leaf");

	assert_eq!(Dto.GetValue(Some("editor.fontSize")), json!(16));

	assert_eq!(
		Dto.GetValue(Some("editor")),
		json!({ "fontSize": 16 }),
		"a.b must store b under a, never replace a"
	);

	Dto.SetValue("editor.tabSize", json!(4))
		.expect("set sibling");

	assert_eq!(
		Dto.GetValue(Some("editor")),
		json!({ "fontSize": 16, "tabSize": 4 })
	);

	assert!(
		Dto.SetValue("", json!(1)).is_err(),
		"empty path must be refused"
	);

	let mut Scalar =
		MergedConfigurationStateDTO::Create(json!({ "editor": "on" }));

	Scalar.SetValue("editor.fontSize", json!(14))
		.expect("replace scalar intermediate");

	assert_eq!(
		Scalar.GetValue(Some("editor")),
		json!({ "fontSize": 14 })
	);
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

	let Deep = (0..52)
		.map(|Index| format!("k{Index}"))
		.collect::<Vec<_>>()
		.join(".");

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

	let EnvironmentProvider = Read(
		"Configuration/Source/Environment/EnvironmentProvider.rs",
	);

	Contains_All(
		&EnvironmentProvider,
		"EnvironmentProvider.rs",
		&["EffectiveConfigurationForRead"],
	);

	let DispatchMatch = Read(
		"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	);

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&[
			"\"mountain_get_configuration\"",
			"EffectiveConfigurationForRead",
		],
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
	let DispatchMatch = Read(
		"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	);

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&[
			"\"logger:setLogLevel\"",
			"ExtHostLoggerService$setLogLevel",
		],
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

	let Provider = Read(
		"Configuration/Source/Environment/LanguageFeatureProvider.rs",
	);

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

	Contains_All(&Item, "Common TreeView Item.rs", &["pub CheckboxState:Option<Value>"]);

	let ViewState = Read(
		"Configuration/Source/ApplicationState/DTO/TreeViewStateDTO.rs",
	);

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
	let WriteOperations =
		Read("Configuration/Source/Environment/FileSystemProvider/WriteOperations.rs");

	Contains_All(
		&WriteOperations,
		"WriteOperations.rs",
		&[
			"MoveItemToTrash",
			"tmp-",
			"WriteFileImpl",
			"DeleteImpl",
		],
	);

	let Bridge =
		Read("Configuration/Source/Environment/FileSystemProvider/Bridge.rs");

	Contains_All(
		&Bridge,
		"Bridge.rs",
		&["CapabilityTrash", "useTrash"],
	);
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
	// `language:provideCodeActions` -> `CreateEffectForRequest::LanguageFeatures`
	// -> `Environment::ProvideCodeActions`). The legacy typed gRPC
	// `RPC/CocoonService/Provider/ProvideCodeActions.rs` is unreachable and is
	// not what this test reads.
	let LanguageFeatures =
		Read("Configuration/Source/Track/Effect/CreateEffectForRequest/LanguageFeatures.rs");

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

	let DispatchMatch = Read(
		"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	);

	Contains_All(
		&DispatchMatch,
		"DispatchMatch.rs",
		&["starts_with(\"model:\")", "Model::ModelRouter::route"],
	);
}

#[test]
fn Wave11_Update_AutoReply_Gallery_And_DocumentDiff_Are_Wired() {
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
fn Wave12_Canonical_Uri_EditSession_Terminal_Comments_QuickInput_Are_Wired() {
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

	let WindowProvider = Read("Configuration/Source/Environment/WindowProvider.rs");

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

	let WebviewProvider = Read("Configuration/Source/Environment/WebviewProvider.rs");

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

	let Comments =
		Read("../Sky/Source/Function/Sky/Bridge/InstallComments.ts");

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

	let EditorOperations = Read(
		"../Sky/Source/Function/Sky/Bridge/InstallEditorOperations.ts",
	);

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
fn Wave13_Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired() {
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

	let EditorAndOutput = Read(
		"../Sky/Source/Function/Sky/Bridge/InstallEditorAndOutput.ts",
	);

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

	let EditorOperations = Read(
		"../Sky/Source/Function/Sky/Bridge/InstallEditorOperations.ts",
	);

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

	let DispatchMatch = Read(
		"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch.rs",
	);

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

	let LanguageFeatures = Read(
		"../Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures.ts",
	);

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
		&["WorkspaceSymbolProviderRegistry?: CelWorkspaceSymbolProviderRegistryLike;"],
	);

	let CommentsProvider = Read(
		"Configuration/Source/Environment/CommentsProvider.rs",
	);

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

	let Comments = Read(
		"../Sky/Source/Function/Sky/Bridge/InstallComments.ts",
	);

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

	let Notebooks = Read(
		"../Sky/Source/Function/Sky/Bridge/InstallNotebooks.ts",
	);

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
			"Wave13NormalizeNotebookChangeEvents",
			"Wave13NotebookDocumentChangeRoute",
			"\"ExtHostNotebookDocuments$acceptModelChanged\"",
			"Wave7NormalizeNotebookItem(Item)",
			"Wave7WrapSerializable({",
			"const IconPair =",
			"(\"light\" in Item.icon || \"dark\" in Item.icon)",
			"iconDark: IconDark.length > 0 ? IconDark : undefined,",
		],
	);

	let TreeView = Read(
		"../Sky/Source/Function/Sky/Bridge/InstallTreeView.ts",
	);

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

	let Keybinding = Read(
		"Configuration/Source/Environment/KeybindingProvider.rs",
	);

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

	let Synchronization = Read(
		"Configuration/Source/Environment/SynchronizationProvider.rs",
	);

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

	let DebugProvider = Read(
		"Configuration/Source/Environment/DebugProvider.rs",
	);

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
		&[
			"ObserveDapMessage(&StdoutEnvironment, &StdoutSessionID, &Parsed)",
		],
	);

	let ServerAdapter = Read(
		"Configuration/Source/Environment/DebugProvider/ConnectServerAdapter.rs",
	);

	Contains_All(
		&ServerAdapter,
		"ConnectServerAdapter.rs",
		&[
			"ObserveDapMessage(&ReaderEnvironment, &ReaderSessionID, &Parsed)"
		],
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

	let CommonWebview = Read(
		"../Common/Configuration/Source/Webview/Provider.rs",
	);

	Contains_All(
		&CommonWebview,
		"Common Webview/Provider.rs",
		&[
			"async fn RegisterWebviewPanelSerializer(",
			"Options:Option<Value>,",
		],
	);

	let WebviewProvider = Read(
		"Configuration/Source/Environment/WebviewProvider.rs",
	);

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

	let Localization = Read(
		"Configuration/Source/Environment/LocalizationProvider.rs",
	);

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

	let UserInterface = Read(
		"Configuration/Source/Environment/UserInterfaceProvider.rs",
	);

	Contains_All(
		&UserInterface,
		"UserInterfaceProvider.rs",
		&[
			"\"Open dialog returned a non-path result\"",
			"\"Save dialog returned a non-path result\"",
			"match Picked.into_path()",
		],
	);

	let AirUpdate = Read(
		"../Air/Configuration/Source/Updates/UpdateManager.rs",
	);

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
