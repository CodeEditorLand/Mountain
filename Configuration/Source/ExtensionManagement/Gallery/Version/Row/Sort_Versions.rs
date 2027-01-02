//! # LibraryMountain::ExtensionManagement::Gallery::Version::Row::Sort_Versions: Sort_Versions

/// Sorts version rows newest first and, within one version, preferred platform
/// first, then removes duplicate `version@targetPlatform` rows.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Rows: &mut Vec<Value>,

	Preferred: &str,
) {
	Rows.sort_by(|Left, Right| {
		let Left_Platform = M!(Texted(Left, "targetPlatform", "universal"));

		let Right_Platform = M!(Texted(Right, "targetPlatform", "universal"));

		Hosted::ExtensionCompatibility::Version::Compare_Version::Fn(
			M!(Texted(Right, "version", "")),
			M!(Texted(Left, "version", "")),
		)
		.then_with(|| {
			Hosted::ExtensionCompatibility::TargetPlatform::Platform_Rank::Fn(
				Left_Platform,

				Preferred,
			)
			.cmp(&Hosted::ExtensionCompatibility::TargetPlatform::Platform_Rank::Fn(
				Right_Platform,

				Preferred,
			))
		})
		.then_with(|| Left_Platform.cmp(Right_Platform))
	});

	let mut Seen = BBTreeSet::new();

	Rows.retain(|Row| {
		Seen.insert(format!(
			"{}@{}",
			M!(Texted(Row, "version", "")),
			M!(Texted(Row, "targetPlatform", ""))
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
use bbtree::unsync::BBTreeSet;
