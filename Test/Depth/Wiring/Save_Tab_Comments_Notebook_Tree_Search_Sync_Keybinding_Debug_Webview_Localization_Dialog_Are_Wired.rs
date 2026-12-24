//! # LibraryMountain::Test::Depth::Wiring::Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired: Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired

#[test]
fn Fn()
 {
	let Workspace = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace",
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

	let MainThreadEditors = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadEditors",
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
		Read_Tree("Configuration/Source/IPC/WindServiceHandlers/DispatchMatch");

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
			"CommentsSnapshot::Fn(",
		],
	);

	let EditorFlowKind = Read("../Cocoon/Source/Protocol/EditorFlow/State/Value/TabInputKind.ts");

	Contains_All(
		&EditorFlowKind,
		"EditorFlow TabInputKind.ts",
		&[
			"const TabInputKind = {",
			"NotebookInput:",
			"NotebookDiff:",
			"TextDiff:",
			"MultiDiffEditor:",
			"Unknown:",
		],
	);

	let EditorFlowInput = Read("../Cocoon/Source/Protocol/EditorFlow/Normalize/Tab/Function/NormalizeTabInput.ts");

	Contains_All(
		&EditorFlowInput,
		"EditorFlow NormalizeTabInput.ts",
		&[
			"export default (",
			"case TabInputKind.NotebookInput:",
			"case TabInputKind.NotebookDiff:",
			"case TabInputKind.TextDiff:",
			"case TabInputKind.MultiDiffEditor:",
			"kind: TabInputKind.Unknown",
		],
	);

	let EditorFlowDto = Read("../Cocoon/Source/Protocol/EditorFlow/Normalize/Tab/Function/NormalizeTabDto.ts");

	Contains_All(
		&EditorFlowDto,
		"EditorFlow NormalizeTabDto.ts",
		&["RawInput !== undefined", "kind: TabInputKind.Unknown"],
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
		Read_Tree("Configuration/Source/Environment/Language/CommentsProvider");

	Contains_All(
		&CommentsProvider,
		"CommentsProvider.rs",
		&[
			"pub fn Fn(",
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

	let MainThreadNotebooks = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadNotebooks",
	);

	Contains_All(
		&MainThreadNotebooks,
		"MainThreadNotebooks.rs",
		&[
			"EmitNotebookEditorProperties::Fn",
			"\"sky://notebook/editor-properties-changed\"",
			"EmitNotebookDocumentChanged::Fn",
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

	let ReverseNotebook = Read("../Cocoon/Source/Protocol/Reverse/Notebook/Function/NormalizeNotebookChangeEvents.ts");

	Contains_All(
		&ReverseNotebook,
		"Reverse NormalizeNotebookChangeEvents.ts",
		&[
			"NormalizeNotebookChangeEvents",
			"ExtHostNotebookDocuments$acceptModelChanged",
			"NormalizeNotebookItem(Item)",
		],
	);

	let ReverseRoute = Read("../Cocoon/Source/Protocol/Reverse/Notebook/Route/NotebookDocumentChangeRoute.ts");

	Contains_All(
		&ReverseRoute,
		"Reverse NotebookDocumentChangeRoute.ts",
		&["NotebookDocumentChangeRoute", "WrapSerializable({"],
	);

	let ReverseModel = Read("../Cocoon/Source/Protocol/Reverse/Notebook/Route/NotebookModelChangeRoute.ts");

	Contains_All(
		&ReverseModel,
		"Reverse NotebookModelChangeRoute.ts",
		&["NotebookModelChangeRoute", "WrapSerializable({"],
	);

	let ReverseTree = Read("../Cocoon/Source/Protocol/Reverse/Tree/Function/TreeItemOf.ts");

	Contains_All(
		&ReverseTree,
		"Reverse TreeItemOf.ts",
		&[
			"const IconPair =",
			"(\"light\" in Item.icon || \"dark\" in Item.icon)",
			"iconDark: IconDark.length > 0 ? IconDark : undefined,",
		],
	);

	let ReverseTable = Read("../Cocoon/Source/Protocol/Reverse/Route/Value/ReverseNotifications.ts");

	Contains_All(
		&ReverseTable,
		"Reverse ReverseNotifications.ts",
		&["ExtHostNotebookDocuments$acceptModelChanged"],
	);

	let TreeView = Read("../Sky/Source/Function/Sky/Bridge/InstallTreeView/Function/InstallTreeView.ts");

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

	let Search = Read_Tree("Configuration/Source/Environment/Workspace/SearchProvider");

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
		Read_Tree("Configuration/Source/Environment/Language/KeybindingProvider");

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
		Read_Tree("Configuration/Source/Environment/Workspace/SynchronizationProvider");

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
		Read_Tree("Configuration/Source/Environment/Runtime/DebugProvider");

	Contains_All(
		&DebugProvider,
		"DebugProvider.rs",
		&[
			"pub(crate) async fn Fn(",
			"ResolveDapResponse(&Environment.ApplicationState, Message);",
		],
	);

	let SpawnAdapter = Read("Configuration/Source/Environment/Runtime/DebugProvider/SpawnExecutableAdapter.rs");

	Contains_All(
		&SpawnAdapter,
		"SpawnExecutableAdapter.rs",
		&["ObserveDapMessage(&StdoutEnvironment, &StdoutSessionID, &Parsed)"],
	);

	let ServerAdapter = Read("Configuration/Source/Environment/Runtime/DebugProvider/ConnectServerAdapter.rs");

	Contains_All(
		&ServerAdapter,
		"ConnectServerAdapter.rs",
		&["ObserveDapMessage(&ReaderEnvironment, &ReaderSessionID, &Parsed)"],
	);

	let PipeAdapter = Read("Configuration/Source/Environment/Runtime/DebugProvider/ConnectPipeServerAdapter.rs");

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
		Read("../Common/Configuration/Source/Services/Surface/Webview/Provider.rs");

	Contains_All(
		&CommonWebview,
		"Common Webview/Provider.rs",
		&["async fn RegisterWebviewPanelSerializer(", "Options:Option<Value>,"],
	);

	let WebviewProvider =
		Read_Tree("Configuration/Source/Environment/Interface/WebviewProvider");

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
		Read_Tree("Configuration/Source/Environment/Language/LocalizationProvider");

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
		Read_Tree("Configuration/Source/Environment/Interface/UserInterfaceProvider");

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
		Read("../Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs");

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

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Contains_All::Fn as Contains_All;
use crate::Support::Read::Fn as Read;
use crate::Support::Root::Fn as Root;
