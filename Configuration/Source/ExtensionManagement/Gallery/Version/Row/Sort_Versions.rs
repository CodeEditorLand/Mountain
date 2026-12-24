//! # LibraryMountain::ExtensionManagement::Gallery::Version::Row::Sort_Versions: Sort_Versions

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

use crate::ExtensionManagement::Gallery::Platform::Target::Platform_Rank;
use crate::ExtensionManagement::Gallery::Platform::Version::Compare_Version;

/// Sorts version rows newest first and, within one version, preferred platform
/// first, then removes duplicate `version@targetPlatform` rows.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Rows:&mut Vec<Value>, Preferred:&str) {
	Rows.sort_by(|Left, Right| {
		let Left_Version =
			Left.get("version").and_then(Value::as_str).unwrap_or("");

		let Right_Version =
			Right.get("version").and_then(Value::as_str).unwrap_or("");

		let Left_Platform = Left
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("universal");

		let Right_Platform = Right
			.get("targetPlatform")
			.and_then(Value::as_str)
			.unwrap_or("universal");

		Compare_Version::Fn(Right_Version, Left_Version)
			.then_with(|| {
				Platform_Rank::Fn(Left_Platform, Preferred)
					.cmp(&Platform_Rank::Fn(Right_Platform, Preferred))
			})
			.then_with(|| Left_Platform.cmp(Right_Platform))
	});

	let mut Seen = std::collections::HashSet::new();

	Rows.retain(|Row| {
		let Key = format!(
			"{}@{}",
			Row.get("version").and_then(Value::as_str).unwrap_or(""),
			Row.get("targetPlatform").and_then(Value::as_str).unwrap_or("")
		);

		Seen.insert(Key)
	});
}
