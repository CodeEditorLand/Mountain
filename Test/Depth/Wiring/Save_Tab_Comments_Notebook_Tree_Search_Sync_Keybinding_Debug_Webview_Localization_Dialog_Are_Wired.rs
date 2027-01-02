//! # LibraryMountain::Test::Depth::Wiring::Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired: Save_Tab_Comments_Notebook_Tree_Search_Sync_Keybinding_Debug_Webview_Localization_Dialog_Are_Wired

#[test]
fn Fn() {
	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace",
		),
		"Track Workspace.rs",
		&[
			".get(\"saveAs\")",
			"\"sky://workspace/saveAs\"",
			"let SavedURI = if SaveResult.is_null()",
		],
	);

	Contains_All(
		&Read(
			"../Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts",
		),
		"CELExposeAccessor.ts",
		&[
			"TextFile: Resolve(InstantiationService, ITextFileService)",
			"TextFileService: Resolve(InstantiationService, ITextFileService)",
			"textFileService: Resolve(InstantiationService, ITextFileService)",
			"WorkspaceSymbolProviderRegistry: WorkspaceSymbolProviderRegistry,",
		],
	);

	Contains_All(
		&Read_Tree(
			"../Sky/Source/Function/Sky/Bridge/InstallEditorAndOutput.ts",
		),
		"InstallEditorAndOutput",
		&[
			"ExtractSaveURIArg",
			"ResolveSaveResource",
			"ReadCelService<any>(CelServiceKey.TextFileService, Services) ??",
			"TextFileService.save(Resource, {",
			"TextFileService.saveAs(Resource)",
		],
	);

	assert!(
		!Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadEditors",
		)
		.contains("\"sky://editor/tab-close\""),

		"stock renderer owns the tab close flow; the refused MainThreadEditors arms are gone"
	);

	Contains_All(
		&Read_Tree(
			"../Sky/Source/Function/Sky/Bridge/InstallEditorOperations.ts",
		),
		"InstallEditorOperations",
		&[
			"await Register(SkyEvent.EditorTabClose,",
			"await Register(SkyEvent.EditorTabGroupClose,",
			"ResolveEditorGroups",
			"closeEditors(Editors, Options)",
			"closeAllEditors()",
			"EditorGroups.removeGroup(Group)",
			"const TabInputKind = {",
			"ReadInputTypeID(Editor)",
			"input: DescribeTabInput(E, URI)",
			"kind: TabInputKind.TextMerge",
			"kind: TabInputKind.NotebookInput",
			"kind: TabInputKind.Unknown",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch",
		),
		"DispatchMatch.rs",
		&[
			"Input: Option<Value>,",
			"DTO[\"input\"] = Input.clone()",
			"NormalizedTab[\"input\"] = Input.clone()",
			"Entry[\"input\"] = Input.clone()",
			"fn tab_snapshot_dto_preserves_input_descriptor()",
			"\"sky:comments:snapshot\"",
			"CommentsSnapshot::Fn(",
		],
	);

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/EditorFlow/State/Value/TabInputKind.ts",
		),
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

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/EditorFlow/Normalize/Tab/Function/NormalizeTabInput.ts",
		),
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

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/EditorFlow/Normalize/Tab/Function/NormalizeTabDTO.ts",
		),
		"EditorFlow NormalizeTabDTO.ts",
		&["RawInput !== undefined", "kind: TabInputKind.Unknown"],
	);

	Contains_All(
		&Read(
			"../Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Function/Register/TryRegisterAll.ts",
		),
		"InstallLanguageFeatures/Function/Register/TryRegisterAll.ts",
		&[
			"CelServiceKey.WorkspaceSymbolProviderRegistry",
			"const RegisterProvider = (",
			"const Registration = Registry.register(Provider);",
			"WorkspaceSymbolProvider,",
			"\"workspaceSymbolProvider\",",
		],
	);

	Contains_All(
		&Read("../Sky/Source/Function/Sky/Bridge/Services.d.ts"),
		"Services.d.ts",
		&[
			"WorkspaceSymbolProviderRegistry?: CelWorkspaceSymbolProviderRegistryLike;",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Language/CommentsProvider",
		),
		"CommentsProvider.rs",
		&[
			"pub fn Fn(",
			"\"activeThread\": ActiveThread",
			"\"controllers\": Controllers",
			"\"threads\": Threads",
			"CommentingRanges",
		],
	);

	Contains_All(
		&Read("../Sky/Source/Function/Sky/Bridge/InstallComments.ts"),
		"InstallComments.ts",
		&[
			"\"sky:comments:snapshot\"",
			"const FetchSnapshot =",
			"ApplySeed(Answer, true)",
			"await FetchSnapshot();",
			"OnServicesReady(",
			"\"cel:comments:refresh\"",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadNotebooks",
		),
		"MainThreadNotebooks.rs",
		&[
			"NotifyExtHost::Fn",
			"\"ExtHostNotebook$acceptDocumentAndEditorsDelta\"",
			"\"ExtHostNotebook$notebookToData\"",
			"\"sky://workspace/save\"",
			"SkyEvent::Enum::NotebookClosed.AsStr()",
			"SkyEvent::Enum::NotebookCellStatusBar.AsStr()",
			"\"ExtHostNotebookKernels$provideKernelSourceActions\"",
			"\"ExtHostNotebookKernels$provideVariables\"",
		],
	);

	Contains_All(
		&Read_Tree(
			"../Sky/Source/Function/Sky/Bridge/InstallNotebooks.ts",
		),
		"InstallNotebooks",
		&[
			"IsNativeExtensionHostRPC()",
			"NativeExtensionHostOwnsNotebooks",
			"SkyEvent.NotebookOpened",
			"SkyEvent.NotebookClosed",
			"SkyEvent.NotebookCellStatusBar",
			"ExtHostNotebookEditors$acceptEditorPropertiesChanged",
			"ExtHostNotebookEditors$acceptEditorViewColumns",
			"ExtHostNotebookDocuments$acceptModelChanged",
			"NotebookCellsChangeKind.Output",
			"NotebookCellsChangeKind.OutputItem",
			"\"sky:notebook:closed\"",
			"\"sky:notebook:provideKernelSourceActions\"",
			"\"sky:notebook:provideVariables\"",
			"\"sky:notebook:postRendererMessage\"",
		],
	);

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/Reverse/Notebook/Function/NormalizeNotebookChangeEvents.ts",
		),
		"Reverse NormalizeNotebookChangeEvents.ts",
		&[
			"NormalizeNotebookChangeEvents",
			"ExtHostNotebookDocuments$acceptModelChanged",
			"NormalizeNotebookItem(Item)",
		],
	);

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/Reverse/Notebook/Route/NotebookDocumentChangeRoute.ts",
		),
		"Reverse NotebookDocumentChangeRoute.ts",
		&["NotebookDocumentChangeRoute", "WrapSerializable({"],
	);

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/Reverse/Notebook/Route/NotebookModelChangeRoute.ts",
		),
		"Reverse NotebookModelChangeRoute.ts",
		&["NotebookModelChangeRoute", "WrapSerializable({"],
	);

	Contains_All(
		&Read("../Cocoon/Source/Protocol/Reverse/Tree/Function/TreeItemOf.ts"),
		"Reverse TreeItemOf.ts",
		&[
			"const IconPair =",
			"(\"light\" in Item.icon || \"dark\" in Item.icon)",
			"iconDark: IconDark.length > 0 ? IconDark : undefined,",
		],
	);

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/Reverse/Route/Value/ReverseNotifications.ts",
		),
		"Reverse ReverseNotifications.ts",
		&["ExtHostNotebookDocuments$acceptModelChanged"],
	);

	Contains_All(
		&Read(
			"../Sky/Source/Function/Sky/Bridge/InstallTreeView/Function/InstallTreeView.ts",
		),
		"InstallTreeView.ts",
		&[
			"const IconDarkName =",
			"const DarkIcon = ResolveIcon(IconDarkName);",
			"LightIcon.Components ?? DarkIcon.Components",
			"DarkIcon.Components ?? LightIcon.Components",
			"icon: LightComponents,",
			"iconDark: DarkComponents,",
			"iconDarkName: IconDarkName,",
		],
	);

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Workspace/SearchProvider"),
		"SearchProvider.rs",
		&[
			"Pagination is applied after the deterministic resource sort below.",
			"FinalMatches.sort_by(|Left, Right| Left.resource.cmp(&Right.resource));",
			".skip(Offset).take(MaxResults)",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Language/KeybindingProvider",
		),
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

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/SynchronizationProvider",
		),
		"SynchronizationProvider.rs",
		&[
			"PushUserData expects a JSON object payload",
			"Hosted::Persistence::Options::Options::New(SnapshotPath::Schema)",
			"Persistence_Store.Save(&Entries)",
			"\"sync snapshot {} not replaced: {Error}\"",
			"\"sync snapshot {} unreadable: {Error}\"",
			"MaxSnapshotBytes",
			"pub(crate) const Schema: &str = \"sync-userdata\";",
		],
	);

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Runtime/DebugProvider"),
		"DebugProvider.rs",
		&[
			"pub(crate) async fn Fn(",
			"ResolveDAPResponse(&Environment.ApplicationState, Message);",
		],
	);

	Contains_All(
		&Read(
			"Configuration/Source/Environment/Runtime/DebugProvider/SpawnExecutableAdapter.rs",
		),
		"SpawnExecutableAdapter.rs",
		&["ObserveDAPMessage(&StdoutEnvironment, &StdoutSessionID, &Parsed)"],
	);

	Contains_All(
		&Read(
			"Configuration/Source/Environment/Runtime/DebugProvider/ConnectServerAdapter.rs",
		),
		"ConnectServerAdapter.rs",
		&[
			"ObserveDAPMessage(",
			"&ReaderEnvironment,",
			"&ReaderSessionID,",
			"&Parsed,",
		],
	);

	Contains_All(
		&Read(
			"Configuration/Source/Environment/Runtime/DebugProvider/ConnectPipeServerAdapter.rs",
		),
		"ConnectPipeServerAdapter.rs",
		&[
			"ObserveDAPMessage(",
			"&PipeReaderEnvironment",
			"&PipeReaderSessionID",
		],
	);

	Contains_All(
		&Read(
			"../Common/Configuration/Source/Services/Surface/Webview/Provider.rs",
		),
		"Common Webview/Provider.rs",
		&["async fn RegisterWebviewPanelSerializer(", "Options: Option<Value>,"],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Interface/WebviewProvider",
		),
		"WebviewProvider.rs",
		&[
			"async fn RegisterWebviewPanelSerializer(",
			"Options: Option<Value>,",
			"Options: Options.clone(),",
			"\"options\": Options",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Language/LocalizationProvider",
		),
		"LocalizationProvider.rs",
		&[
			"Common::Localization::Resolver::Substitute_Arguments(",
			"Template, &Args,",
			"Localization_Default_Bundle_Path",
			"Locale_Label(&ID)",
		],
	);

	Contains_All(
		&Read(
			"../Common/Configuration/Source/Workbench/Localization/Resolver.rs",
		),
		"Localization Resolver.rs",
		&[
			"pub fn Substitute_Arguments(",
			"Inner.bytes().all(|Byte| Byte.is_ascii_digit())",
			"if let Some(Argument) = Args.get(Position)",
			"Result.push_str(Argument);",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Interface/UserInterfaceProvider",
		),
		"UserInterfaceProvider.rs",
		&[
			"\"Open dialog returned a non-path result\"",
			"\"Save dialog returned a non-path result\"",
			"match Picked.into_path()",
		],
	);

	Contains_All(
		&Read(
			"../Common/Configuration/Source/Domain/UpdateSignature/Verify.rs",
		),
		"Common UpdateSignature/Verify.rs",
		&[
			"LAND_UPDATE_PUBLIC_KEY",
			"Invalid LAND_UPDATE_PUBLIC_KEY (base64)",
			"ring::signature::{ED25519, UnparsedPublicKey}",
			"UnparsedPublicKey::new(&ED25519, &PublicKey)",
			"Update signature did not verify for {:?}",
		],
	);

	Contains_All(
		&Read(
			"../Air/Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs",
		),
		"Air UpdateManager VerifySignature.rs",
		&["Common::Domain::UpdateSignature::Verify::Fn(file_path, signature)"],
	);
}

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	State::ConfigurationState::StateConfigurationState as ConfigurationState,
};

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
