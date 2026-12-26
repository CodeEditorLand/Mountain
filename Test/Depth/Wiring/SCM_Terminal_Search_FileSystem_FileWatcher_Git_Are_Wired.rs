//! # LibraryMountain::Test::Depth::Wiring::SCM_Terminal_Search_FileSystem_FileWatcher_Git_Are_Wired: SCM_Terminal_Search_FileSystem_FileWatcher_Git_Are_Wired

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/SCM",
		),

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

			"SkyRequest::Fn(Environment, \"sky://scm/command\", Payload).await",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Transport/SourceControlManagementProvider",
		),

		"SourceControlManagementProvider.rs",

		&[
			"async fn CreateSourceControl(",

			"async fn UpdateSourceControlGroup(",

			"async fn RegisterInputBox(",

			"async fn RegisterQuickDiffProvider(",

			"pub(crate) async fn Fn(",

			"pub(crate) async fn Fn(",

			"pub(crate) async fn Fn(",

			"StoreInputBoxValue",

			"StoreInputBoxPlaceholder",

			"StoreInputBoxEnablement",

			"StoreInputBoxVisibility",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/DispatchMatch",
		),

		"DispatchMatch.rs SCM arm",

		&[
			"use Common::SourceControlManagement::Provider::Trait as _;",

			".GetSourceControls()",
		],
	);

	let Terminal = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Terminal",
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

			"ProviderIDOf::Fn",

			"TerminalIDOf::Fn",
		],
	);

	assert!(
		!Terminal.contains("ProviderIDParamOf"),

		"the duplicate provider-id parser is gone"
	);

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Runtime/TerminalProvider"),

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

	Contains_All(
		&Read(
			"Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/TerminalRouter.rs",
		),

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

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/Search",
		),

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

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Workspace/SearchProvider"),

		"SearchProvider.rs",

		&[
			"async fn TextSearch(",

			"pub(crate) fn Fn(",

			"FileSearchProviders",

			"TextSearchProviders",

			"AITextSearchProviders",
		],
	);

	Contains_All(
		&Read(
			"Configuration/Source/IPC/WindServiceHandlers/Editor/Search/SearchRouter.rs",
		),

		"SearchRouter.rs",

		&[
			"Search_Find_In_Files",

			"Search_Find_Files",

			"Search_Cancel",

			"Search_Clear_Cache",
		],
	);

	Contains_All(
		&Read(
			"Configuration/Source/RPC/Cocoon/CocoonService/Protocol/GenericRequest/FileSystem/Provider/UnregisterProvider.rs",
		),

		"UnregisterProvider.rs",

		&[
			"crate::Environment::SearchProvider::Helpers::PruneSearchProviders::Fn(",

			"Handle,",

			"&Scheme,",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/FileSystem",
		),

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

			"LocalPathOf::Fn",

			"EmitProviderFileEvents",

			"\"sky://vfs/fileChange\"",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/FileSystemProvider",
		),

		"FileSystemProvider.rs",

		&[
			"impl Reader::Trait for MountainEnvironment",

			"impl Writer::Trait for MountainEnvironment",

			"impl FileSystem::Provider::Trait for MountainEnvironment",

			"ResolveSchemePair::Fn",

			"URLScheme::Fn",

			"Bridge::ReadFile::Fn",

			"Bridge::WriteFile::Fn",

			"Bridge::Rename::Fn",

			"Bridge::Copy::Fn",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/FileSystemProvider/Bridge",
		),

		"Bridge.rs",

		&[
			"pub async fn Fn(",

			"pub async fn Fn(",

			"\"fs.readFile\"",

			"\"fs.writeFile\"",

			"\"fs.stat\"",
		],
	);

	let FileWatcher = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/FileWatcher",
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

			"Bridge::Watch::Unwatch::Fn",

			"WatchFilterOf",
		],
	);

	assert!(
		!FileWatcher.contains("fn ResourceOf("),

		"the duplicate resource-string helper is gone"
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/Native/FileSystem/Native/File/FileWatch",
		),

		"FileWatch.rs",

		&[
			"WatchHandleSequence",

			"HasSessionShape",

			"\"file:watch: missing resource\"",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/Git",
		),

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

use std::path::PathBuf;

use serde_json::json;

use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
