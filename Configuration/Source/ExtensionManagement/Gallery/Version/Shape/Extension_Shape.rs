//! # LibraryMountain::ExtensionManagement::Gallery::Version::Shape::Extension_Shape: Extension_Shape

/// The metadata every gallery extension row carries, shared by the search and
/// detail mappers.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Namespace:&str,

	Name:&str,

	Entry:&Value,

	Versions:Vec<Value>,
) -> Value {

	let Icon = M!(Entry
		|> Key("files")
		|> Child("icon")
		|> Texted
		|> Or(""));

	let Display = M!(Texted(Entry, "displayName", Name));

	let Description = M!(Texted(Entry, "description", ""));

	let Categories =
		M!(Entry |> Key("categories") |> Listed |> Clone |> Default);

	let Tags = M!(Entry |> Key("tags") |> Listed |> Clone |> Default);

	let Updated =
		Timestamp_Ms::Fn(Entry.get("timestamp").unwrap_or(&Value::Null));

	let Target = M!(Texted(Entry, "targetPlatform", "universal"));

	// Open VSX marks a version as pre-release with a `preRelease` boolean that
	// is independent of the version string (rust-analyzer's 0.4.3168 carries
	// no semver `-pre` suffix). Surface it on the extension and on the primary
	// version row so the workbench offers the pre-release channel and applies
	// its pre-release filter correctly.
	let PreRelease =
		Entry.get("preRelease").and_then(Value::as_bool).unwrap_or(false)

			|| Versions
				.first()
				.and_then(|Row| Row.get("isPreReleaseVersion"))
				.and_then(Value::as_bool)
				.unwrap_or(false);

	let Has_PreRelease = PreRelease
		|| Versions.iter().any(|Row| {
			Row.get("isPreReleaseVersion").and_then(Value::as_bool)

				== Some(true)
		});

	let Has_Release = !PreRelease
		|| Versions.iter().any(|Row| {
			Row.get("isPreReleaseVersion").and_then(Value::as_bool)

				== Some(false)
		});

	json!({
		"categories": Categories,
		"description": Description,
		"displayName": Display,
		"engine": M!(Entry
		|> Key("engines")
		|> Child("vscode")
		|> Texted
		|> Or("")),
		"hasPreReleaseVersion": Has_PreRelease,
		"hasReleaseVersion": Has_Release,
		"iconUrl": Icon,
		"identifier": { "id": format!("{Namespace}.{Name}") },
		"installCount": M!(Numbered(Entry, "downloadCount", 0)),
		"lastUpdated": Updated,
		"name": Name,
		"preRelease": PreRelease,
		"publishedDate": Updated,
		"publisher": {
			"displayName": Namespace,
			"publisherName": Namespace,
		},
		"publisherDisplayName": Namespace,
		"rating": M!(Float(Entry, "averageRating", 0.0)),
		"shortDescription": Description,
		"state": 0,
		"tags": Tags,
		"targetPlatform": Target,
		"versions": Versions,
	})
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

use crate::ExtensionManagement::Gallery::Version::Shape::Timestamp_Ms;
