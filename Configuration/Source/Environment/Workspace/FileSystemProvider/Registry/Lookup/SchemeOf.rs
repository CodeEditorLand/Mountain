//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Registry::Lookup::SchemeOf: leaf

/// Returns the lowercased scheme when `Text` is a URI with a valid non-`file`
/// scheme; `None` for a bare path or a `file:` URI.
pub fn Fn(Text:&str) -> Option<String> {
	let Trimmed = Text.trim();

	if Trimmed.is_empty() {
		return None;
	}

	let Colon = Trimmed.find(':')?;

	if Colon == 0 {
		return None;
	}

	let Scheme = &Trimmed[..Colon];

	let mut Characters = Scheme.chars();

	let First = Characters.next()?;

	if !First.is_ascii_alphabetic() {
		return None;
	}

	if !Characters.all(|Character| {
		Character.is_ascii_alphanumeric()
			|| matches!(Character, '+' | '-' | '.')
	}) {
		return None;
	}

	// A single letter followed by ':' is a Windows drive (`C:\...`), not a
	// URI scheme.
	if Scheme.len() == 1 {
		return None;
	}

	let Normalized = Scheme.to_ascii_lowercase();

	if Normalized == "file" {
		return None;
	}

	Some(Normalized)
}

use std::collections::HashMap;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde_json::{Value, json};
use crate::dev_log;
