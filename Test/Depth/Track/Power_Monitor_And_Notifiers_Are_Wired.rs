//! # LibraryMountain::Test::Depth::Track::Power_Monitor_And_Notifiers_Are_Wired: Power_Monitor_And_Notifiers_Are_Wired

#[test]
fn Fn() {
	let Services = Read_Tree(
		"Configuration/Source/Track/Effect/CreateEffectForRequest/MainThread/MainThreadServices",
	);

	Contains_All(
		&Services,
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

	let Run = Read("Configuration/Source/Binary/Main/Entry/Run.rs");

	Contains_All(&Run, "Run.rs", &["StartPowerMonitor"]);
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
