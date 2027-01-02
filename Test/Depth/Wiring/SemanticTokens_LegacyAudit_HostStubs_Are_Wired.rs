//! # LibraryMountain::Test::Depth::Wiring::SemanticTokens_LegacyAudit_HostStubs_Are_Wired: SemanticTokens_LegacyAudit_HostStubs_Are_Wired

#[test]
fn Fn() {
	Contains_All(
		&Read(
			"Configuration/Source/Environment/Language/LanguageFeatureProvider/FeatureMethods/Provide/Completion/ProvideSemanticTokensFull.rs",
		),
		"ProvideSemanticTokensFull.rs",
		&[
			"previous_result_id:Option<String>",
			"json!(Text)",
			"json!(0)",
			"$provideDocumentSemanticTokens(handle, resource, previousResultId:",
		],
	);

	Contains_All(
		&Read(
			"Configuration/Source/Environment/Language/LanguageFeatureProvider/FeatureMethods/Provide/Completion/ProvideDocumentRangeSemanticTokens.rs",
		),
		"ProvideDocumentRangeSemanticTokens.rs",
		&[
			"previous_result_id:Option<String>",
			"let _ = previous_result_id;",
			"super::super::super::Wire::Range::Fn(&range_dto)",
			"$provideDocumentRangeSemanticTokens(handle, resource, range, token)",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures",
		),
		"LanguageFeatures.rs",
		&[
			"PreviousResultIDOf::Fn(",
			"\"language:provideSemanticTokens\"",
			"\"language:provideDocumentRangeSemanticTokens\"",
		],
	);

	assert!(
		Read_Tree(
			"Configuration/Source/Environment/Language/LanguageFeatureProvider"
		)
		.contains("PreviousResultID:Option<String>"),
		"LanguageFeatureProvider trait forwards previous_result_id"
	);

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/Reverse/Language/SemanticToken/Function/SemanticTokenPreviousResultOf.ts",
		),
		"Cocoon/Protocol/Reverse/Language/SemanticToken/Function/SemanticTokenPreviousResultOf.ts",
		&[
			"SemanticTokenPreviousResultOf",
			"// ===== Semantic-token previousResultId coercion (append-only) =====",
		],
	);

	Contains_All(
		&Read(
			"../Cocoon/Source/Protocol/Reverse/Language/SemanticToken/Route/SemanticTokenRoutes.ts",
		),
		"Cocoon/Protocol/Reverse/Language/SemanticToken/Route/SemanticTokenRoutes.ts",
		&[
			"const SemanticTokenRoutes: Record<string, ReverseRoute> = {",
			"SemanticTokenPreviousResultOf(Args[2])",
		],
	);

	Contains_All(
		&Read(
			"../Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Provider/DocumentSemanticTokensProvider.ts",
		),
		"Sky/InstallLanguageFeatures/Provider/DocumentSemanticTokensProvider.ts",
		&["previousResultId: Previous.raw", "PreviousSemanticResultOf"],
	);

	Contains_All(
		&Read(
			"../Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Provider/DocumentRangeSemanticTokensProvider.ts",
		),
		"Sky/InstallLanguageFeatures/Provider/DocumentRangeSemanticTokensProvider.ts",
		&["SemanticTokenRangePositions"],
	);

	Contains_All(
		&Read("Configuration/Source/RPC/Cocoon/CocoonService.rs"),
		"RPC/CocoonService.rs",
		&[
			"## Typed handler families",
			"only the four generic RPCs above",
			"Handler::Live::Initialization::CancelOperation",
		],
	);

	for Deleted in [
		"Configuration/Source/RPC/Cocoon/CocoonService/Handler/Legacy.rs",
		"Configuration/Source/RPC/Cocoon/CocoonService/Handler/Live/Window.rs",
		"Configuration/Source/RPC/Cocoon/CocoonService/Handler/Live/Terminal/AcceptTerminalOpened.rs",
	] {
		assert!(
			!Root::Fn().join(Deleted).exists(),
			"{Deleted}: dead Cocoon handler module stays absent"
		);
	}

	assert!(
		!Root::Fn()
			.join("Configuration/Source/Environment/Runtime/TasksProvider")
			.exists(),
		"the retired TasksProvider is gone; the stock TS/Node Tasks service owns the capability"
	);

	assert!(
		Read("Test/Depth/Track/Hover_And_CodeAction_Contexts_Are_Forwarded.rs")
			.contains("legacy typed gRPC"),
		"Depth test documents that ProvideCodeActions is not a typed gRPC handler"
	);

	for (File, Marker) in [
		(
			"Configuration/Source/IPC/WindServiceHandlers/Telemetry/V8InspectProfiling.rs",
			"Does not sample V8 CPU",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/Process/MCP.rs",
			"Installed servers are process-local",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataProfiles.rs",
			"Profiles are process-local",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguagePacks.rs",
			"Does not download, install or resolve language packs",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/Editor/UI/Themes/ThemesList.rs",
			"Does not include themes contributed by installed extensions",
		),
	] {
		let Stub = Read(File);

		assert!(
			Stub.contains("## Limits") && Stub.contains(Marker),
			"{File}: host stub must document its Limits"
		);
	}

	Contains_All(
		&Read("../Cocoon/Source/Protocol/Relay.ts"),
		"Cocoon/Protocol/Relay.ts",
		&["until their 120 s timeout resolves them as", "cancelled"],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadLanguageModels",
		),
		"MainThreadLanguageModels.rs",
		&[
			"pub mod ReverseRequestCancellable;",
			"Vine::Client::Dispatch::SendRequest::Cancellable::Fn(",
			"CancelSettingsSearch::Fn",
			"ForgetSettingsSearchCancellation::Fn",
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

	let NotebookHelpers = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadNotebooks",
	);

	for Removed in [
		"\"editType\"",
		"\"executionState\"",
		"\"executionSummary\".to_string()",
		"\"synthetic\": true",
		"A `createExecution` may arrive for a notebook the workbench",
	] {
		assert!(
			!NotebookHelpers.contains(Removed),
			"MainThreadNotebooks: deleted execution-projection token {Removed} stays absent"
		);
	}

	let Bootstrap = Read("Configuration/Source/Command/Bootstrap.rs");

	assert!(
		Bootstrap.contains("former native explorer")
			&& !Bootstrap.contains("FileExplorerViewProvider"),
		"Bootstrap: the native explorer provider registration is removed"
	);

	for File in [
		"Configuration/Source/RPC/Legacy/SCM.rs",
		"Configuration/Source/RPC/Legacy/Processes.rs",
		"Configuration/Source/RPC/Legacy/Debug.rs",
	] {
		assert!(
			!Root().join(File).exists(),
			"{File}: removed placeholder RPC module stays absent"
		);
	}

	Contains_All(
		&Read("Configuration/Source/RPC/Service/Commands/CommandValidation.rs"),
		"CommandValidation.rs",
		&[
			"## Limits",
			"delegating to the canonical",
			"ValidateCommandParameters::Fn",
		],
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
