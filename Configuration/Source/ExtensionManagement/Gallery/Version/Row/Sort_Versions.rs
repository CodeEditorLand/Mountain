//! # LibraryMountain::ExtensionManagement::Gallery::Version::Row::Sort_Versions: Sort_Versions

/// Sorts version rows newest first and, within one version, preferred platform
/// first, then removes duplicate `version@targetPlatform` rows.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Rows:&mut Vec<Value>,

	Preferred:&str,
) {

	Rows.sort_by(|Left, Right| {
		let Left_Platform = Left
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("universal");

		let Right_Platform = Right
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("universal");

		Compare_Version::Fn(
			Right.get("version").and_then(Value::as_str).unwrap_or(""),

			Left.get("version").and_then(Value::as_str).unwrap_or(""),
		)
		.then_with(|| {
			Platform_Rank::Fn(Left_Platform, Preferred)
				.cmp(&Platform_Rank::Fn(Right_Platform, Preferred))
		})
		.then_with(|| Left_Platform.cmp(Right_Platform))
	});

	let mut Seen = std::collections::HashSet::new();

	Rows.retain(|Row| {
		Seen.insert(format!(
			"{}@{}",

			Row.get("version").and_then(Value::as_str).unwrap_or(""),

			Row.get("targetPlatform").and_then(Value::as_str).unwrap_or("")
		))
	});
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

use crate::ExtensionManagement::Gallery::Platform::{
	Target::Platform_Rank,
	Version::Compare_Version,
};
