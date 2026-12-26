//! # LibraryMountain::Test::Depth::Wiring::Canonical_URI_EditSession_Terminal_Comments_QuickInput_Are_Wired: Canonical_URI_EditSession_Terminal_Comments_QuickInput_Are_Wired

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Workspace/WorkspaceProvider",
		),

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

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/Workspace",
		),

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

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Interface/WindowProvider"),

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

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadLanguageModels",
		),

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

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Interface/WebviewProvider",
		),

		"WebviewProvider.rs",

		&[
			"RegisterWebviewPanelSerializer",

			"Options:Options.clone()",

			"\"options\": Options",
		],
	);

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Runtime/TerminalProvider"),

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

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Runtime/Terminal"),

		"Terminal.rs",

		&["bash.rc", "zsh.zsh", "fish.fish", "powershell.ps1"],
	);

	Contains_All(
		&Read_Tree("Configuration/Source/Environment/Core/OrphanProvider"),

		"OrphanProvider.rs",

		&["Clear_On_Reconnect", "ClearTerminalProviderPhases"],
	);

	Contains_All(
		&Read(
			"../Rest/Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts",
		),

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

	Contains_All(
		&Read("../Sky/Source/Function/Sky/Bridge/InstallComments.ts"),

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

	Contains_All(
		&Read(
			"../Sky/Source/Function/Sky/Bridge/InstallProgressTerminalWorkSpace.ts",
		),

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

	Contains_All(
		&Read("../Sky/Source/Function/Sky/Bridge/InstallEditorOperations.ts"),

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

	Contains_All(
		&Read("../Sky/Source/Function/Sky/Bridge/InstallSearch.ts"),

		"InstallSearch.ts",

		&[
			"isCancellationRequested",

			"onCancellationRequested",

			"cancel: true",

			"searchId: SearchID",

			"startAiSettingsSearch",
		],
	);

	Contains_All(
		&Read("../Sky/Source/Function/Sky/Bridge/InstallUIRequests.ts"),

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

use crate::Support::{
	Contains_All::Fn as Contains_All,
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
