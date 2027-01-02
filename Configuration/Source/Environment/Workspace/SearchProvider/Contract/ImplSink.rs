//! # LibraryMountain::Environment::Workspace::SearchProvider::Contract::ImplSink: records one matching line with its preview, line number and column ranges, and resets the trailing-context budget

impl Sink for PerFileSink {
	type Error = io::Error;

	/// Records one matching line with its preview, line number and column
	/// ranges, and resets the trailing-context budget.
	fn matched(
		&mut self,

		_Searcher: &Searcher,

		Mat: &SinkMatch<'_>,
	) -> Result<bool, Self::Error> {
		let RawLine = Mat.bytes();

		// Trim trailing newline so the preview text the renderer shows
		// doesn't carry a stray empty line break.
		let TrimmedLen = if RawLine.ends_with(b"\r\n") {
			RawLine.len().saturating_sub(2)
		} else if RawLine.last() == Some(&b'\n') {
			RawLine.len().saturating_sub(1)
		} else {
			RawLine.len()
		};

		let LineBytes = &RawLine[..TrimmedLen];

		// Cap preview length at 512 bytes - super-long minified lines
		// would otherwise force the renderer to layout massive rows
		// AND make the byte→char map below grow proportionally.
		const PreviewByteCap: usize = 512;

		let CapBytes = LineBytes.len().min(PreviewByteCap);

		// Round down to the nearest UTF-8 boundary so `from_utf8_lossy`
		// doesn't replace half a multibyte char with U+FFFD.
		let SafeCap = (0..=CapBytes)
			.rev()
			.find(|&I| {
				I == 0 || I == LineBytes.len() || (LineBytes[I] & 0xC0) != 0x80
			})
			.unwrap_or(0);

		let Preview =
			String::from_utf8_lossy(&LineBytes[..SafeCap]).to_string();

		// `line_number(true)` was set on the SearcherBuilder so this
		// returns Some(n) (1-based). Default to 1 if we somehow lose
		// it - rendering "line 0" looked wrong even when the rest of
		// the data was correct.
		let LineNumber = Mat.line_number().unwrap_or(1);

		// VS Code measures columns in UTF-16 code units: one BMP scalar is
		// one code unit, one non-BMP scalar is a surrogate pair (two code
		// units), so scalar-offset columns would shift highlights on
		// non-BMP lines. Build a byte→UTF-16-code-unit map ONCE per line so
		// every column lookup is O(log n) (binary search) instead of O(n)
		// per call; on match-dense minified lines that collapses the
		// per-line work from quadratic to linear.
		let mut ByteBoundaries: Vec<usize> =
			Vec::with_capacity(Preview.len() / 2 + 1);

		let mut CodeUnitOffsets: Vec<u64> =
			Vec::with_capacity(Preview.len() / 2 + 1);

		let mut Units = 0u64;

		for (B, Ch) in Preview.char_indices() {
			ByteBoundaries.push(B);

			CodeUnitOffsets.push(Units);

			Units += Ch.len_utf16() as u64;
		}

		ByteBoundaries.push(Preview.len()); // Sentinel for end-of-string.

		CodeUnitOffsets.push(Units);

		let ByteToChar = |Byte: usize| -> u64 {
			match ByteBoundaries.binary_search(&Byte) {
				Ok(Index) => CodeUnitOffsets[Index],

				Err(Index) => {
					CodeUnitOffsets.get(Index).copied().unwrap_or(Units)
				},
			}
		};

		// Walk the line bytes and collect every sub-line range the
		// matcher hits. Multiple matches per line are common
		// (e.g. searching for `test` in `test test`); each becomes its
		// own ColumnRange so the renderer underlines them all. Cap at
		// `MaxColumnsPerLine` to bound work on pathological lines
		// where a regex matches every character (e.g. `.` or `\w`
		// against a long minified line).
		const MaxColumnsPerLine: usize = 100;

		let mut Columns: Vec<ColumnRange> = Vec::new();

		let mut CaptureGroups: Vec<CaptureGroup> = Vec::new();

		let CaptureCount = self.matcher.capture_count();

		let mut Caps = self.matcher.new_captures().ok();

		let mut StartByte = 0usize;

		// Search within the truncated preview so columns line up with
		// the preview text the renderer will display.
		let SearchBytes = &LineBytes[..SafeCap];

		while StartByte <= SearchBytes.len()
			&& Columns.len() < MaxColumnsPerLine
		{
			// Prefer the captures API when the pattern has groups: it yields
			// the whole match (group 0) plus every participating capture.
			let (WholeStart, WholeEnd) = match Caps.as_mut() {
				Some(Caps) if CaptureCount > 1 => {
					match self.matcher.captures_at(
						SearchBytes,
						StartByte,
						&mut *Caps,
					) {
						Ok(true) => {
							let Some(Whole) = Caps.get(0) else {
								break;
							};

							for Index in 1..Caps.len() {
								if let Some(Group) = Caps.get(Index) {
									CaptureGroups.push(CaptureGroup {
										end: ByteToChar(Group.end()),
										index: Index,
										start: ByteToChar(Group.start()),
									});
								}
							}

							(Whole.start(), Whole.end())
						},

						_ => break,
					}
				},

				_ => {
					match self.matcher.find_at(SearchBytes, StartByte) {
						Ok(Some(M)) => (M.start(), M.end()),

						_ => break,
					}
				},
			};

			if WholeStart >= SearchBytes.len() {
				break;
			}

			Columns.push(ColumnRange {
				end: ByteToChar(WholeEnd),
				start: ByteToChar(WholeStart),
			});

			// `WholeEnd == WholeStart` happens for zero-width matches
			// (e.g. `\b`); advance by one byte to avoid an infinite loop.
			StartByte =
				if WholeEnd == WholeStart { WholeEnd + 1 } else { WholeEnd };
		}

		let NewMatch = TextMatch {
			captures: CaptureGroups,

			columns: Columns,

			context_after: Vec::new(),

			context_before: std::mem::take(&mut self.before),

			line_number: LineNumber,

			preview: Preview,
		};

		self.after_remaining = self.after_cap;

		// Accumulate per file; `finish` merges once into the shared results.
		self.own.push(NewMatch);

		// Continue searching
		Ok(true)
	}

	/// Context lines around a match: `After` lines attach to the last match
	/// of this file, `Before` lines accumulate for the next match.
	fn context(
		&mut self,

		_Searcher: &Searcher,

		Context: &SinkContext<'_>,
	) -> Result<bool, Self::Error> {
		let RawLine = Context.bytes();

		let TrimmedLen = if RawLine.ends_with(b"\r\n") {
			RawLine.len().saturating_sub(2)
		} else if RawLine.last() == Some(&b'\n') {
			RawLine.len().saturating_sub(1)
		} else {
			RawLine.len()
		};

		let Line = String::from_utf8_lossy(&RawLine[..TrimmedLen]).to_string();

		match Context.kind() {
			grep_searcher::SinkContextKind::Before => {
				if self.before_cap > 0 {
					self.before.push(Line);

					if self.before.len() > self.before_cap {
						self.before.remove(0);
					}
				}
			},

			grep_searcher::SinkContextKind::After => {
				if self.after_remaining > 0 {
					self.after_remaining -= 1;

					if let Some(Last) = self.own.last_mut() {
						Last.context_after.push(Line);
					}
				}
			},

			grep_searcher::SinkContextKind::Other => {},
		}

		Ok(true)
	}

	/// Merge this file's matches into the shared results once per file.
	fn finish(
		&mut self,

		_Searcher: &Searcher,

		_: &SinkFinish,
	) -> Result<(), Self::Error> {
		if self.own.is_empty() {
			return Ok(());
		}

		let FileURI = url::Url::from_file_path(&self.path)
			.map_err(|_| {
				io::Error::new(
					io::ErrorKind::InvalidInput,
					"Could not convert path to URL",
				)
			})?
			.to_string();

		let mut ResultsGuard = self.results.lock().map_err(|Error| {
			io::Error::new(io::ErrorKind::Other, Error.to_string())
		})?;

		let Own = std::mem::take(&mut self.own);

		#[cfg(not(feature = "ReactorSearch"))]
		match ResultsGuard.Index.get(&FileURI).copied() {
			Some(Index) => {
				ResultsGuard.Files[Index].matches.extend(Own);
			},

			None => {
				let Index = ResultsGuard.Files.len();

				let _ = ResultsGuard.Index.insert(FileURI.clone(), Index);

				ResultsGuard
					.Files
					.push(FileMatch { matches: Own, resource: FileURI });
			},
		}

		#[cfg(feature = "ReactorSearch")]
		ResultsGuard.Merge(FileURI, Own);

		Ok(())
	}
}

use std::{
	io,
	path::PathBuf,
	sync::{Arc, Mutex},
};

use Common::{
	Error::Common as Error_Common,
	Search,
	Search::WorkbenchSearch as _,
};
use async_trait::async_trait;
use globset::{Glob, GlobMatcher};
use grep_matcher::{Captures as _, Matcher};
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{
	Searcher,
	SearcherBuilder,
	Sink,
	SinkContext,
	SinkFinish,
	SinkMatch,
};
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::Emitter;

use super::super::{
	super::super::{MountainEnvironment::MountainEnvironment, Utility},
	Types::{
		CaptureGroup::TypesCaptureGroupRowType as CaptureGroup,
		ColumnRange::TypesColumnRangeRowType as ColumnRange,
		FileMatch::TypesFileMatchRowType as FileMatch,
		PerFileSink::TypesPerFileSink as PerFileSink,
		TextMatch::TypesTextMatchRowType as TextMatch,
	},
};
use crate::dev_log;
