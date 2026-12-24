//! # LibraryMountain::ExtensionManagement::Gallery::Platform::Engine::Parse_Range: Parse_Range

/// Parses one `engines.vscode` range; `None` for a malformed range.
pub(in crate::ExtensionManagement::Gallery) fn Fn(Text:&str) -> Option<Version_Range::Struct> {
	let Trimmed = Text.trim();

	if Trimmed == "*" {
		return Some(Version_Range::Struct {
			Caret:false,
			Minimum:false,
			Major:0,
			MajorEqual:false,
			Minor:0,
			MinorEqual:false,
			NotBefore:None,
			Patch:0,
			PatchEqual:false,
		});
	}

	let (Caret, Minimum, Rest) = if let Some(Rest) = Trimmed.strip_prefix('^') {
		(true, false, Rest)
	} else if let Some(Rest) = Trimmed.strip_prefix(">=") {
		(false, true, Rest)
	} else {
		(false, false, Trimmed)
	};

	let Core = Rest.split(['-', '+']).next().unwrap_or(Rest);

	let NotBefore =
		Rest.split_once('-').and_then(|(_, Suffix)| Parse_NotBefore::Fn(Suffix));

	let Parts:Vec<&str> = Core.split('.').collect();

	if Parts.len() < 2 || Parts.len() > 3 {
		return None;
	}

	let mut Values = [(0u64, false); 3];

	for (Index, Part) in Parts.iter().enumerate() {
		if Part.eq_ignore_ascii_case("x") || *Part == "*" {
			Values[Index] = (0, false);
		} else {
			let Number = Part.parse::<u64>().ok()?;

			Values[Index] = (Number, true);
		}
	}

	Some(Version_Range::Struct {
		Caret,
		Minimum,
		Major:Values[0].0,
		MajorEqual:Values[0].1,
		Minor:Values[1].0,
		MinorEqual:Values[1].1,
		NotBefore,
		Patch:Values[2].0,
		PatchEqual:Values[2].1,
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

use crate::ExtensionManagement::Gallery::Platform::Engine::Parse_NotBefore;
use crate::ExtensionManagement::Gallery::Platform::Engine::Version_Range;
