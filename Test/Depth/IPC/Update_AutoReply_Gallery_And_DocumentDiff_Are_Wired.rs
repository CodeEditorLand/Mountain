//! # LibraryMountain::Test::Depth::IPC::Update_AutoReply_Gallery_And_DocumentDiff_Are_Wired: Update_AutoReply_Gallery_And_DocumentDiff_Are_Wired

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

#[test]
fn Fn() {
	let TerminalRouter = Read("Configuration/Source/IPC/WindServiceHandlers/Native/Terminal/TerminalRouter.rs");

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

	let Gallery = Read_Tree("Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/GalleryManifest");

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

	let Services = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices",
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
			"DocumentDiffLcs::Fn",
			"DocumentDiffCoarse::Fn",
		],
	);
}
