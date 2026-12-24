//! # LibraryMountain::Test::Depth::Support::Root: shared test helper

/// Root of the Mountain crate.
pub fn Fn() -> PathBuf { PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

use std::path::PathBuf;

use serde_json::json;
use LibraryMountain::ApplicationState::{
	DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	State::ConfigurationState::Struct as ConfigurationState,
};
use crate::Support::Read_Tree::Fn as Read_Tree;
use crate::Support::Contains_All::Fn as Contains_All;
use crate::Support::Read::Fn as Read;
