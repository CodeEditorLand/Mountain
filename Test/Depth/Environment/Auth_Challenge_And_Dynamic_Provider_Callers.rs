//! # LibraryMountain::Test::Depth::Environment::Auth_Challenge_And_Dynamic_Provider_Callers: Auth_Challenge_And_Dynamic_Provider_Callers

#[test]
fn Fn() {

	Contains_All(
		&Read("../Common/Configuration/Source/Contract/Authentication.rs"),

		"Common Authentication.rs",

		&[
			"async fn GetSessionsFromChallenges",

			"async fn CreateSessionFromChallenges",

			"async fn RegisterDynamicAuthProvider",

			"async fn RegisterXaaAuthProvider",
		],
	);

	Contains_All(
		&Read_Tree(
			"Configuration/Source/Environment/Language/AuthenticationProvider",
		),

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
