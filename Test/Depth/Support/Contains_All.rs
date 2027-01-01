//! # LibraryMountain::Test::Depth::Support::Contains_All: shared test helper

/// Asserts `Text` contains every marker in `Markers`.
pub fn Fn(Text: &str, Label: &str, Markers: &[&str]) {
	for Marker in Markers {
		assert!(
			Text.contains(Marker),
			"{Label}: missing source marker {Marker:?}"
		);
	}
}

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	State::ConfigurationState::StateConfigurationState as ConfigurationState,
};

use crate::Support::{
	Read::Fn as Read,
	Read_Tree::Fn as Read_Tree,
	Root::Fn as Root,
};
