//! # Mountain::IPC::DevLog::AppDataPrefix: app-data prefix resolution
//!
//! ## Contract
//!
//! - `Fn() -> Option<&'static str>`: resolves entries under
//!   `~/Library/Application Support` whose name starts with `land.editor.` and
//!   contains `mountain`.
//! - `MUST` prefer an entry ending with the binary signature built from
//!   `CARGO_PKG_NAME`, else return the first matching entry.
//! - `MUST` cache the first resolved prefix in `Resolved` and stop retrying
//!   once found; a failed lookup leaves `Retry` true so later calls try again.
//! - Refuses a lookup while another thread holds `Retry` (mechanism: `try_lock`
//!   returns `None`), and refuses when `HOME` is unset or the base directory
//!   cannot be read (mechanism: `?` / `match` -> `None`).
//!
//! ## Limits
//!
//! - The base path is macOS-specific (`~/Library/Application Support`); other
//!   platforms return `None` unless that directory exists.
//! - A miss is retried on every call until a prefix resolves; there is no
//!   backoff or attempt cap.
//! - `Resolved` is never cleared; a wrong first match is permanent for the
//!   process.

use std::sync::{Mutex, OnceLock};

// Two-phase resolution:
// • `Resolved` is set permanently once we find a real prefix.
// • `Retry` records whether resolution may still be attempted; a miss leaves
//   it true so later writes retry after Tauri has created the directory,
//   rather than caching None forever and routing all logs to /tmp.
/// Cached resolved app-data prefix; set once a matching directory is found.
static Resolved:OnceLock<String> = OnceLock::new();

/// Guard allowing retries until the first successful resolution.
static Retry:Mutex<bool> = Mutex::new(true);

/// Resolve and cache the Mountain app-data directory under
/// `~/Library/Application Support`, or return `None` when unavailable.
pub fn Fn() -> Option<&'static str> {
	match Resolved.get() {
		Some(S) => {
			return Some(S.as_str());
		},

		None => {},
	}

	// Skip this attempt when another caller holds the retry guard.
	let Ok(mut Guard) = Retry.try_lock() else {
		return None;
	};

	if !*Guard {
		return None;
	}

	match DetectAppDataPrefix() {
		Some(Prefix) => {
			// Resolved may already be set by a concurrent caller - that's fine.
			let _ = Resolved.set(Prefix);

			*Guard = false;
			return Resolved.get().map(String::as_str);
		},

		None => {},
	}

	// Not found yet - leave Retry=true so the next write retries.
	None
}

/// Build the lowercase dot-joined signature from the last up-to-four
/// underscore-separated segments of `CARGO_PKG_NAME`.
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

/// Split a PascalCase/digit segment into words at case and digit boundaries.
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

/// Scan the app-data base directory for a `land.editor.*mountain` entry,
/// preferring one that ends with the binary signature.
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
