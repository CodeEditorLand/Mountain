//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Parse_NotBefore: Parse_NotBefore

/// Parses a `-YYYYMMDD[HH[MM]]` engine pre-release suffix into
/// `(year, month, day, hour, minute)`; `None` for any other suffix.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Suffix:&str,
) -> Option<(u16, u8, u8, u8, u8)> {

	let Digits = Suffix.trim();

	if !Digits.chars().all(|Character| Character.is_ascii_digit()) {
		return None;
	}

	if !matches!(Digits.len(), 8 | 10 | 12) {
		return None;
	}

	let Year = Digits.get(0..4)?.parse::<u16>().ok()?;

	let Month = Digits.get(4..6)?.parse::<u8>().ok()?;

	let Day = Digits.get(6..8)?.parse::<u8>().ok()?;

	let Hour =
		Digits.get(8..10).and_then(|Text| Text.parse::<u8>().ok()).unwrap_or(0);

	Some((
		Year,

		Month,

		Day,

		Hour,

		Digits
			.get(10..12)
			.and_then(|Text| Text.parse::<u8>().ok())
			.unwrap_or(0),
	))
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
