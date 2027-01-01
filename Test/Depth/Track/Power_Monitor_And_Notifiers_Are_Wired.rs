//! # LibraryMountain::Test::Depth::Track::Power_Monitor_And_Notifiers_Are_Wired: Power_Monitor_And_Notifiers_Are_Wired

#[test]
fn Fn() {

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices",
		),

		"MainThreadServices.rs",

		&[
			"pub mod StartPowerMonitor;",

			"EnsurePowerMonitor::Fn",

			"ExtHostPower$onDidChangeOnBatteryPower",

			"ExtHostPower$onDidChangeThermalState",

			"ExtHostPower$onDidLockScreen",

			"ExtHostPower$onDidUnlockScreen",

			"ExtHostPower$onDidSuspend",

			"ExtHostPower$onDidResume",

			"ExtHostPower$onWillShutdown",

			"ExtHostPower$onDidChangeSpeedLimit",

			"pub mod NotifyWillShutdown;",

			"pub mod NotifySpeedLimit;",
		],
	);

	Contains_All(
		&Read("Configuration/Source/Binary/Main/Entry/Run.rs"),

		"Run.rs",

		&["StartPowerMonitor"],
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
