//! # LibraryMountain::Test::Depth::Wiring::SemanticTokens_LegacyAudit_HostStubs_Are_Wired: SemanticTokens_LegacyAudit_HostStubs_Are_Wired

#[test]
fn Fn() {
	let Full = Read("Configuration/Source/Environment/Language/LanguageFeatureProvider/FeatureMethods/Provide/Completion/ProvideSemanticTokensFull.rs");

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

	let Range = Read("Configuration/Source/Environment/Language/LanguageFeatureProvider/FeatureMethods/Provide/Completion/ProvideDocumentRangeSemanticTokens.rs");

	Contains_All(
		&Range,
		"ProvideDocumentRangeSemanticTokens.rs",
		&[
			"previous_result_id:Option<String>",
			"let _ = previous_result_id;",
			"super::super::super::Wire::Range::Fn(&range_dto)",
			"$provideDocumentRangeSemanticTokens(handle, resource, range, token)",
		],
	);

	let Ipc = Read_Tree("Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/LanguageFeatures");

	Contains_All(
		&Ipc,
		"LanguageFeatures.rs",
		&[
			"PreviousResultIdOf::Fn(",
			"\"language:provideSemanticTokens\"",
			"\"language:provideDocumentRangeSemanticTokens\"",
		],
	);

	let Provider =
		Read_Tree("Configuration/Source/Environment/Language/LanguageFeatureProvider");

	assert!(
		Provider.contains("PreviousResultId:Option<String>"),
		"LanguageFeatureProvider trait forwards previous_result_id"
	);

	let ReverseToken = Read("../Cocoon/Source/Protocol/Reverse/Language/SemanticToken/Function/SemanticTokenPreviousResultOf.ts");

	Contains_All(
		&ReverseToken,
		"Cocoon/Protocol/Reverse/Language/SemanticToken/Function/SemanticTokenPreviousResultOf.ts",
		&[
			"SemanticTokenPreviousResultOf",
			"// ===== Semantic-token previousResultId coercion (append-only) =====",
		],
	);

	let ReverseRoutes = Read("../Cocoon/Source/Protocol/Reverse/Language/SemanticToken/Route/SemanticTokenRoutes.ts");

	Contains_All(
		&ReverseRoutes,
		"Cocoon/Protocol/Reverse/Language/SemanticToken/Route/SemanticTokenRoutes.ts",
		&[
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

	let CocoonService = Read("Configuration/Source/RPC/Cocoon/CocoonService.rs");

	Contains_All(
		&CocoonService,
		"RPC/CocoonService.rs",
		&[
			"## Legacy typed handler families",
			"only the four generic RPCs above",
			"remaining catalog row has a live emitter",
		],
	);

	let ExecuteTask =
		Read("Configuration/Source/RPC/Cocoon/CocoonService/Handler/Legacy/Task/ExecuteTask.rs");

	Contains_All(
		&ExecuteTask,
		"RPC/CocoonService/Task/ExecuteTask.rs",
		&["## Legacy", "Unreachable typed gRPC handler"],
	);

	let TasksProvider =
		Read_Tree("Configuration/Source/Environment/Runtime/TasksProvider");

	assert!(
		TasksProvider
			.contains("channels were removed from the `SkyEvent` table"),
		"TasksProvider documents the dead task channels"
	);

	let Depth = Read("Test/Depth/Track/Hover_And_CodeAction_Contexts_Are_Forwarded.rs");

	assert!(
		Depth.contains("legacy typed gRPC"),
		"Depth test documents that ProvideCodeActions is not a typed gRPC handler"
	);

	for (File, Marker) in [
		(
			"Configuration/Source/IPC/WindServiceHandlers/Telemetry/V8InspectProfiling.rs",
			"Does not sample V8 CPU",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/Process/ProcessTunnel.rs",
			"Does not open or manage a network tunnel",
		),
		(
			"Configuration/Source/IPC/WindServiceHandlers/Process/RemoteTunnel.rs",
			"Does not connect to any tunnel service",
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

	let Relay = Read("../Cocoon/Source/Protocol/Relay.ts");

	Contains_All(
		&Relay,
		"Cocoon/Protocol/Relay.ts",
		&["until their 120 s timeout resolves them as", "cancelled"],
	);

	let LanguageModels = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadLanguageModels",
	);

	Contains_All(
		&LanguageModels,
		"MainThreadLanguageModels.rs",
		&[
			"pub mod ReverseRequestCancellable;",
			"Vine::Client::Dispatch::SendRequest::Cancellable::Fn(",
			"CancelSettingsSearch::Fn",
			"ForgetSettingsSearchCancellation::Fn",
		],
	);

	let LanguageModelProvider =
		Read("Configuration/Source/Environment/Language/LanguageModelProvider.rs");

	Contains_All(
		&LanguageModelProvider,
		"LanguageModelProvider.rs",
		&["links to the in-flight", "through Vine's cancellable send"],
	);

	let Notebooks = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadNotebooks",
	);

	Contains_All(
		&Notebooks,
		"MainThreadNotebooks.rs",
		&[
			"\"editType\"",
			"\"executionState\"",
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
		"Configuration/Source/RPC/Legacy/SCM.rs",
		"Configuration/Source/RPC/Legacy/Processes.rs",
		"Configuration/Source/RPC/Legacy/Debug.rs",
		"Configuration/Source/RPC/Service/Commands/CommandValidation.rs",
	] {
		let Placeholder = Read(File);

		assert!(
			Placeholder.contains("Legacy/unreachable"),
			"{File}: placeholder RPC module is marked legacy"
		);
	}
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
