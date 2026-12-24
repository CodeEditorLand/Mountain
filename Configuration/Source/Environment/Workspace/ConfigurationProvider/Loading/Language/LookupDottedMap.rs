//! # LibraryMountain::Environment::Workspace::ConfigurationProvider::Loading::Language::LookupDottedMap: leaf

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

use super::super::Load::Fn::Fn as Fn;
/// Looks `Path` up as a dot-separated path starting at the map `Node`.
pub(in crate::Environment::Workspace::ConfigurationProvider::Loading) fn Fn<'a>(
	Node:&'a Map<String, Value>,

	Path:&str,
) -> Option<&'a Value> {
	let mut Parts = Path.split('.');

	let First = Parts.next()?;

	let mut Current = Node.get(First)?;

	for Segment in Parts {
		Current = Current.get(Segment)?;
	}

	Some(Current)
}
