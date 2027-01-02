//! # LibraryMountain::ExtensionManagement::Gallery::Version::Shape::To_Extension: To_Extension

/// One search entry mapped to the gallery extension shape the workbench
/// revives (`identifier`, `publisher`, `versions`, display metadata).
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Entry: &Value,

	Preferred: &str,

	Options: &Query_Options::OptionsQuery_Options,
) -> Option<Value> {
	let Namespace = Entry.get("namespace")?.as_str()?;

	let Name = Entry.get("name")?.as_str()?;

	if !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Namespace)

		|| !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Name)

	{
		return None;
	}

	let Versions = Search_Versions::Fn(Entry, Preferred, Options);

	if Options.Active() && Versions.is_empty() {
		return None;
	}

	Some(Extension_Shape::Fn(Namespace, Name, Entry, Versions))
}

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

use crate::ExtensionManagement::Gallery::{
	Options::Query_Options,
	Version::{Row::Search_Versions, Shape::Extension_Shape},
};
