//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Parse_ProductDate: Parse_ProductDate

/// Parses a product date (`2024-01-01T12:30:00Z`, `2024-01-01 12:30`,
/// `2024-01-01` or compact `YYYYMMDD[HHMM]`) into the same comparison tuple as
/// `Parse_NotBefore`.
pub(in crate::ExtensionManagement::Gallery) fn Fn(
	Text:&str,
) -> Option<(u16, u8, u8, u8, u8)> {

	let Digits:String =
		Text.chars().filter(|Character| Character.is_ascii_digit()).collect();

	if Digits.len() < 8 {
		return None;
	}

	let Year = Digits.get(0..4)?.parse::<u16>().ok()?;

	let Month = Digits.get(4..6)?.parse::<u8>().ok()?;

	let Day = Digits.get(6..8)?.parse::<u8>().ok()?;

	let Hour =
		Digits.get(8..10).and_then(|Part| Part.parse::<u8>().ok()).unwrap_or(0);

	Some((
		Year,

		Month,

		Day,

		Hour,

		Digits
			.get(10..12)
			.and_then(|Part| Part.parse::<u8>().ok())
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
