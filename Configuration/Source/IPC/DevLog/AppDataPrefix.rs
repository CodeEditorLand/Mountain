//! # Mountain::IPC::DevLog::AppDataPrefix
//!
//! ## What this is
//!
//! Resolves the Tauri app-data prefix for this profile (`land.editor.*mountain`
//! under `~/Library/Application Support`): strict suffix match against the
//! binary signature built from `CARGO_PKG_NAME`, else the first `*.mountain`
//! candidate; two-phase `RESOLVED`/`RETRY` so a miss retries later.
//!
//! ## What it refuses
//!
//! - No matching directory or a locked retry guard: `None`.

use std::sync::{Mutex, OnceLock};

// Two-phase resolution:
// • `RESOLVED` is set permanently once we find a real prefix.
// • `FAILED_ONCE` records whether the first attempt returned None so
//   subsequent writes can retry after Tauri has created the directory,
//   rather than caching None forever and routing all logs to /tmp.
static RESOLVED:OnceLock<String> = OnceLock::new();

static RETRY:Mutex<bool> = Mutex::new(true);

pub fn Fn() -> Option<&'static str> {
	match RESOLVED.get() {
		Some(S) => {
			return Some(S.as_str());
		},

		None => {},
	}

	// Fast-path: guard without taking the mutex if we already have a result.
	let Ok(mut Guard) = RETRY.try_lock() else {
		return None;
	};

	if !*Guard {
		return None;
	}

	match DetectAppDataPrefix() {
		Some(Prefix) => {
			// RESOLVED may already be set by a concurrent caller - that's fine.
			let _ = RESOLVED.set(Prefix);

			*Guard = false;
			return RESOLVED.get().map(String::as_str);
		},

		None => {},
	}

	// Not found yet - leave RETRY=true so the next write retries.
	None
}

fn BinarySignature() -> String {
	let PackageName = env!("CARGO_PKG_NAME");

	let Segments:Vec<&str> = PackageName.split('_').collect();

	let Take = Segments.len().min(4);

	let Start = Segments.len().saturating_sub(Take);

	Segments[Start..]
		.iter()
		.flat_map(|Segment| SplitPascalCaseIntoWords(Segment))
		.collect::<Vec<String>>()
		.join(".")
		.to_ascii_lowercase()
}

fn SplitPascalCaseIntoWords(Segment:&str) -> Vec<String> {
	let mut Words:Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut PrevWasUpper = false;

	let mut PrevWasDigit = false;

	for Ch in Segment.chars() {
		let IsUpper = Ch.is_ascii_uppercase();

		let IsDigit = Ch.is_ascii_digit();

		let NeedBreak = !Current.is_empty()
			&& ((IsUpper && !PrevWasUpper)
				|| (IsDigit != PrevWasDigit && !Current.is_empty()));

		if NeedBreak {
			Words.push(std::mem::take(&mut Current));
		}

		Current.push(Ch);

		PrevWasUpper = IsUpper;

		PrevWasDigit = IsDigit;
	}

	if !Current.is_empty() {
		Words.push(Current);
	}

	Words.into_iter().filter(|Word| !Word.is_empty()).collect()
}

fn DetectAppDataPrefix() -> Option<String> {
	let Home = std::env::var("HOME").ok()?;

	let Base = format!("{}/Library/Application Support", Home);

	let Signature = BinarySignature();

	let mut FirstMatchingMountain:Option<String> = None;

	match std::fs::read_dir(&Base) {
		Ok(Entries) => {
			for Entry in Entries.flatten() {
				let Name = Entry.file_name();

				let Name = Name.to_string_lossy().into_owned();

				if !Name.starts_with("land.editor.")
					|| !Name.contains("mountain")
				{
					continue;
				}

				if Name.ends_with(&Signature) {
					return Some(format!("{}/{}", Base, Name));
				}

				if FirstMatchingMountain.is_none() {
					FirstMatchingMountain = Some(format!("{}/{}", Base, Name));
				}
			}
		},

		Err(_) => {},
	}

	FirstMatchingMountain
}
