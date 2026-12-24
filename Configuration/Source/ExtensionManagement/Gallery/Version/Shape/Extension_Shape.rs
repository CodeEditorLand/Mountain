//! # LibraryMountain::ExtensionManagement::Gallery::Version::Shape::Extension_Shape: Extension_Shape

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

use crate::ExtensionManagement::Gallery::Version::Shape::Timestamp_Ms;

/// The metadata every gallery extension row carries, shared by the search and
/// detail mappers.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Namespace:&str,

	Name:&str,

	Entry:&Value,

	Versions:Vec<Value>,
) -> Value {
	let Icon = Entry
		.get("files")
		.and_then(|Files| Files.get("icon"))
		.and_then(Value::as_str)
		.unwrap_or("");

	let Display =
		Entry.get("displayName").and_then(Value::as_str).unwrap_or(Name);

	let Description =
		Entry.get("description").and_then(Value::as_str).unwrap_or("");

	let Categories = Entry
		.get("categories")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Tags = Entry
		.get("tags")
		.and_then(Value::as_array)
		.cloned()
		.unwrap_or_default();

	let Updated = Timestamp_Ms::Fn(Entry.get("timestamp").unwrap_or(&Value::Null));

	let Target = Entry
		.get("targetPlatform")
		.and_then(Value::as_str)
		.unwrap_or("universal");

	let Engine = Entry
		.get("engines")
		.and_then(|Engines| Engines.get("vscode"))
		.and_then(Value::as_str)
		.unwrap_or("");

	json!({
		"categories": Categories,
		"description": Description,
		"displayName": Display,
		"engine": Engine,
		"iconUrl": Icon,
		"identifier": { "id": format!("{Namespace}.{Name}") },
		"installCount": Entry.get("downloadCount").and_then(Value::as_u64).unwrap_or(0),
		"lastUpdated": Updated,
		"name": Name,
		"publishedDate": Updated,
		"publisher": {
			"displayName": Namespace,
			"publisherName": Namespace,
		},
		"publisherDisplayName": Namespace,
		"rating": Entry.get("averageRating").and_then(Value::as_f64).unwrap_or(0.0),
		"shortDescription": Description,
		"state": 0,
		"tags": Tags,
		"targetPlatform": Target,
		"versions": Versions,
	})
}
