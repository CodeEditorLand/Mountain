//! # LibraryMountain::Test::Depth::Support::Contains_All: shared test helper

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Read::Fn as Read;
use crate::Support::Root::Fn as Root;

/// Asserts `Text` contains every marker in `Markers`.
pub fn Fn(Text:&str, Label:&str, Markers:&[&str]) {
	for Marker in Markers {
		assert!(
			Text.contains(Marker),
			"{Label}: missing source marker {Marker:?}"
		);
	}
}
