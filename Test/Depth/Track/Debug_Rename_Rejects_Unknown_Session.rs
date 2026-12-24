//! # LibraryMountain::Test::Depth::Track::Debug_Rename_Rejects_Unknown_Session: Debug_Rename_Rejects_Unknown_Session

#[test]
fn Fn() {
	let Debug = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/Debug",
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
