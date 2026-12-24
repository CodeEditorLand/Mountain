//! # LibraryMountain::IPC::WindServiceHandlers::UserData::Update::Shared::Version::Compare_Version::Fn: Compare_Version
//!

use std::{
	cmp::Ordering,
	path::{Path, PathBuf},
};

use serde_json::Value;

use sha2::Digest;

/// Compares two dotted version strings segment by segment, numerically.
///
/// A leading `v` and a `-` pre-release suffix are ignored; a segment with no
/// leading ASCII digits compares as `0`, and missing segments compare as `0`.
pub fn Fn(Left:&str, Right:&str) -> Ordering {
	let Parse = |Text:&str| -> Vec<u64> {
		Text.trim()
			.trim_start_matches('v')
			.split('-')
			.next()
			.unwrap_or("")
			.split('.')
			.map(|Part| {
				Part.chars()
					.take_while(|Each| Each.is_ascii_digit())
					.collect::<String>()
					.parse::<u64>()
					.unwrap_or(0)
			})
			.collect()
	};

	let LeftParts = Parse(Left);

	let RightParts = Parse(Right);

	let Width = LeftParts.len().max(RightParts.len());

	for Index in 0..Width {
		let L = LeftParts.get(Index).copied().unwrap_or(0);

		let R = RightParts.get(Index).copied().unwrap_or(0);

		match L.cmp(&R) {
			Ordering::Equal => continue,

			Other => {
				return Other;
			},
		}
	}

	Ordering::Equal
}
