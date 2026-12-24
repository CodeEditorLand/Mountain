//! # LibraryMountain::Test::Depth::Environment::Auth_Challenge_And_Dynamic_Provider_Callers: Auth_Challenge_And_Dynamic_Provider_Callers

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
	let Trait = Read("../Common/Configuration/Source/Contract/Authentication.rs");

	Contains_All(
		&Trait,
		"Common Authentication.rs",
		&[
			"async fn GetSessionsFromChallenges",
			"async fn CreateSessionFromChallenges",
			"async fn RegisterDynamicAuthProvider",
			"async fn RegisterXaaAuthProvider",
		],
	);

	let Provider =
		Read_Tree("Configuration/Source/Environment/Language/AuthenticationProvider");

	Contains_All(
		&Provider,
		"AuthenticationProvider.rs",
		&[
			"async fn GetSessionsFromChallenges",
			"async fn CreateSessionFromChallenges",
			"async fn RegisterDynamicAuthProvider",
			"async fn RegisterXaaAuthProvider",
			"\"getSessionsFromChallenges\"",
			"\"createSessionFromChallenges\"",
			"\"registerDynamicAuthProvider\"",
			"\"registerXaaAuthProvider\"",
		],
	);
}
