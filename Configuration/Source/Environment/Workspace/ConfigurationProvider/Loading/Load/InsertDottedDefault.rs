//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Load::InsertDottedDefault: leaf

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

use super::Fn::Fn as Fn;
use self::Fn as InsertDottedDefault;
/// Insert a value into `target` at the dotted path `git.enabled`,
/// creating intermediate object nodes as needed. Mirrors
/// `InspectConfigurationValue`'s `try_fold` traversal so a lookup
/// for `git.enabled` finds `target["git"]["enabled"]`.
pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) fn Fn(
	Target:&mut Map<String, Value>,

	dotted:&str,

	value:Value,
) {
	let parts:Vec<&str> = dotted.split('.').collect();

	if parts.is_empty() {
		return;
	}

	if parts.len() == 1 {
		Target.insert(parts[0].to_string(), value);

		return;
	}

	let head = parts[0];

	let entry = Target
		.entry(head.to_string())
		.or_insert_with(|| Value::Object(Map::new()));

	if !entry.is_object() {
		// Conflicting prior insert (e.g. another extension declared
		// `git` as a non-object). Replace with a fresh map so we don't
		// silently drop the deeper key. Last-writer-wins matches the
	// merge precedence in `Loading::Load::Fn::Fn`.
		*entry = Value::Object(Map::new());
	}

	match entry.as_object_mut() {
		Some(child) => {
			// Walk the rest of the dotted path recursively. Re-build a
			// `Map<String, Value>` and insert from there, then move it
			// back. (Borrow-checker-friendly variant of in-place
			// recursion.)
			let mut sub = std::mem::take(child);

			InsertDottedDefault(&mut sub, &parts[1..].join("."), value);

			*child = sub;
		},

		None => {},
	}
}
