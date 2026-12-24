//! # LibraryMountain::Test::Depth::Wiring::Canonical_Uri_EditSession_Terminal_Comments_QuickInput_Are_Wired: Canonical_Uri_EditSession_Terminal_Comments_QuickInput_Are_Wired

#[test]
fn Fn() {
	let WorkspaceProvider =
		Read_Tree("Configuration/Source/Environment/Workspace/WorkspaceProvider");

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

	let Workspace = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace",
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
		Read_Tree("Configuration/Source/Environment/Interface/WindowProvider");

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

	let LanguageModels = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadLanguageModels",
	);

	Contains_All(
		&LanguageModels,
		"MainThreadLanguageModels.rs",
		&[
			"\"startAiSettingsSearch\"",
			"\"cancel\"",
			"\"searchId\"",
			"CancelSettingsSearch::Fn",
			"IsSettingsSearchCancelled::Fn",
			"CancelledSettingsSearches",
			"\"cancelled\": true",
		],
	);

	let WebviewProvider =
		Read_Tree("Configuration/Source/Environment/Interface/WebviewProvider");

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
		Read_Tree("Configuration/Source/Environment/Runtime/TerminalProvider");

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

	let TerminalScripts = Read_Tree("Configuration/Source/Environment/Runtime/Terminal");

	Contains_All(
		&TerminalScripts,
		"Terminal.rs",
		&["bash.rc", "zsh.zsh", "fish.fish", "powershell.ps1"],
	);

	let Orphan = Read_Tree("Configuration/Source/Environment/Core/OrphanProvider");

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
