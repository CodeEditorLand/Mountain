//! # LibraryMountain::Test::Depth::IPC::Update_AutoReply_Gallery_And_DocumentDiff_Are_Wired: Update_AutoReply_Gallery_And_DocumentDiff_Are_Wired

#[test]
fn Fn() {

	Contains_All(
		&Read(
			"Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/TerminalRouter.rs",
		),

		"TerminalRouter.rs",

		&[
			"Local_PTY_Install_Auto_Reply",

			"useCustomAnswer",

			"UseCustomAnswer:UseCustom",

			"A default answer never replaces a custom one",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/GalleryManifest",
		),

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

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices/Support",
		),

		"MainThreadServices/Support.rs",

		&[
			"DocumentDiffLcs::Fn",

			"DocumentDiffCoarse::Fn",

			"DocumentDiffMoves::Fn",
		],
	);

	assert!(
		!Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices",
		)
		.contains("\"computeDocumentDiff\""),

		"stock renderer owns computeDocumentDiff; the refused MainThread arm is gone"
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
