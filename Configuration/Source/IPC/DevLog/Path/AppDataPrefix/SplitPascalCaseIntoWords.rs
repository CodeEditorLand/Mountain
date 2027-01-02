//! # LibraryMountain::IPC::DevLog::Path::AppDataPrefix::SplitPascalCaseIntoWords: split a PascalCase/digit segment into words at case and digit boundaries

/// Split a PascalCase/digit segment into words at case and digit boundaries.
pub(in crate::IPC::DevLog::Output::Path::AppDataPrefix) fn Fn(
	Segment: &str,
) -> Vec<String> {
	let mut Words: Vec<String> = Vec::new();

	let mut Current = String::new();

	let mut PrevWasUpper = false;

	let mut PrevWasDigit = false;

	for Ch in Segment.chars() {
		let IsUpper = Ch.is_ascii_uppercase();

		let IsDigit = Ch.is_ascii_digit();

		if !Current.is_empty()
			&& ((IsUpper && !PrevWasUpper)
				|| (IsDigit != PrevWasDigit && !Current.is_empty()))
		{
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

use std::sync::{Mutex, OnceLock};
