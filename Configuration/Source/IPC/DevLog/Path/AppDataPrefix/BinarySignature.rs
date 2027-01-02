//! # LibraryMountain::IPC::DevLog::Path::AppDataPrefix::BinarySignature: build the lowercase dot-joined signature from the last up-to-four underscore-separated segments of `CARGO_PKG_NAME`

/// Build the lowercase dot-joined signature from the last up-to-four
/// underscore-separated segments of `CARGO_PKG_NAME`.
pub(in crate::IPC::DevLog::Output::Path::AppDataPrefix) fn Fn() -> String {
	let PackageName = env!("CARGO_PKG_NAME");

	let Segments: Vec<&str> = PackageName.split('_').collect();

	let Take = Segments.len().min(4);

	let Start = Segments.len().saturating_sub(Take);

	Segments[Start..]
		.iter()
		.flat_map(|Segment| SplitPascalCaseIntoWords(Segment))
		.collect::<Vec<String>>()
		.join(".")
		.to_ascii_lowercase()
}

use std::sync::{Mutex, OnceLock};

use crate::IPC::DevLog::Path::AppDataPrefix::SplitPascalCaseIntoWords::Fn as SplitPascalCaseIntoWords;
