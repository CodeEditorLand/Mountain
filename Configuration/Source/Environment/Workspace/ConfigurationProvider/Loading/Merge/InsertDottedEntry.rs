//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Merge::InsertDottedEntry: leaf

use std::{
	collections::HashMap,
	path::PathBuf,
	sync::{Arc, Mutex, OnceLock},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Effect::RunTime::Trait as _,
	Error::Common as Error_Common,
	FileSystem::ReadFile::Fn as ReadFile,
};
use serde_json::{Map, Value};
use tauri::Manager;
use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::Struct as MergedConfigurationStateDTO,
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	Environment::Utility,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
	dev_log,
};

use super::MergeValues::Fn as MergeValues;
use super::super::Load::Fn::Fn as Fn;
/// Splits one dotted configuration key into nested object nodes and merges
/// `Entry` into the leaf. Non-dotted keys merge object values recursively;
/// scalars and arrays replace the existing value.
pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) fn Fn(Tree:&mut Map<String, Value>, Key:&str, Entry:Value) {
	let Parts:Vec<&str> = Key.split('.').collect();

	let Some((Last, Parents)) = Parts.split_last() else {
		return;
	};

	let mut Current = Tree;

	for Segment in Parents {
		let Child = Current
			.entry((*Segment).to_string())
			.or_insert_with(|| Value::Object(Map::new()));

		if !Child.is_object() {
			*Child = Value::Object(Map::new());
		}

		Current = match Child.as_object_mut() {
			Some(Next) => Next,

			None => return,
		};
	}

	match Current.get_mut(*Last) {
		Some(Existing) => MergeValues(Existing, Entry),

		None => {
			Current.insert((*Last).to_string(), Entry);
		},
	}
}
