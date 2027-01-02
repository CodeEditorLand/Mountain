//! # LibraryMountain::ExtensionManagement::Gallery::Version::Shape::Detail_Extension: Detail_Extension

/// One detail entry mapped to the same shape; the primary version carries the
/// platform-selected download.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Meta: &Value,

	Preferred: &str,

	Download: &str,

	Platform: &str,

	Include_All: bool,

	Options: &Query_Options::OptionsQuery_Options,
) -> Option<Value> {
	let Namespace = Meta.get("namespace")?.as_str()?;

	let Name = Meta.get("name")?.as_str()?;

	if !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Namespace)

		|| !Hosted::ExtensionCompatibility::TargetPlatform::Is_Safe_Registry_Segment::Fn(Name)

	{
		return None;
	}

	let Versions = Detail_Versions::Fn(
		Meta,
		Preferred,
		Download,
		Platform,
		Include_All,
		Options,
	);

	Some(Extension_Shape::Fn(Namespace, Name, Meta, Versions))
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
	Version::{Row::Detail_Versions, Shape::Extension_Shape},
};
