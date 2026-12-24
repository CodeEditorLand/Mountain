//! # LibraryMountain::ExtensionManagement::Gallery::Version::Shape::To_Extension: To_Extension

use std::{
	cmp::Ordering,
	path::PathBuf,
	sync::{
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Map, Value, json};

use crate::ExtensionManagement::Gallery::Options::Query_Options;
use crate::ExtensionManagement::Gallery::Platform::Target::Is_Safe_Segment;
use crate::ExtensionManagement::Gallery::Version::Row::Search_Versions;
use crate::ExtensionManagement::Gallery::Version::Shape::Extension_Shape;

/// One search entry mapped to the gallery extension shape the workbench
/// revives (`identifier`, `publisher`, `versions`, display metadata).
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Entry:&Value,

	Preferred:&str,

	Options:&Query_Options::Struct,
) -> Option<Value> {
	let Namespace = Entry.get("namespace")?.as_str()?;

	let Name = Entry.get("name")?.as_str()?;

	if !Is_Safe_Segment::Fn(Namespace) || !Is_Safe_Segment::Fn(Name) {
		return None;
	}

	let Versions = Search_Versions::Fn(Entry, Preferred, Options);

	if Options.Active() && Versions.is_empty() {
		return None;
	}

	Some(Extension_Shape::Fn(Namespace, Name, Entry, Versions))
}
