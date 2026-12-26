//! # LibraryMountain::VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::Test: unit tests
//!
//! ## Contract
//!
//! - Asserts `PositionOffsetTransformer.getOffset` parity
//!   (`positionToOffsetImpl.ts:77-135`): line starts at each `\n`, CRLF line
//!   text excludes `\r`, out-of-range line/column clamps to EOF or the line
//!   end, and UTF-16 columns map to UTF-8 byte offsets.
//!
//! ## Limits
//!
//! - Offsets are UTF-8 byte offsets (Rust indexing) rather than JavaScript
//!   UTF-16 indices; ASCII cases are identical, non-ASCII cases assert the byte
//!   equivalent of the same position.

/// Line-start offsets are `[0]` for empty text and the byte after every `\n`.
#[test]
fn LineOffsets() {
	assert_eq!(ComputeLineOffsets::Fn(""), vec![0]);

	assert_eq!(ComputeLineOffsets::Fn("abc"), vec![0]);

	assert_eq!(ComputeLineOffsets::Fn("a\nb\n"), vec![0, 2, 4]);

	assert_eq!(ComputeLineOffsets::Fn("\n"), vec![0, 1]);

	// A lone `\r` does not start a line.
	assert_eq!(ComputeLineOffsets::Fn("a\rb"), vec![0]);
}

/// LF and CRLF line endings resolve to the same offsets for the line text;
/// a CRLF line ends before its `\r`.
#[test]
fn LfAndCrlfLineEnds() {
	let Lf = "ab\ncd";

	let LfOffsets = ComputeLineOffsets::Fn(Lf);

	assert_eq!(LfOffsets, vec![0, 3]);

	assert_eq!(LinePosToOffset::Fn(&LfOffsets, Lf, 0, 0), 0);

	assert_eq!(LinePosToOffset::Fn(&LfOffsets, Lf, 0, 1), 1);

	assert_eq!(LinePosToOffset::Fn(&LfOffsets, Lf, 0, 2), 2);

	// Past the line end clamps to the offset of the terminator.
	assert_eq!(LinePosToOffset::Fn(&LfOffsets, Lf, 0, 99), 2);

	assert_eq!(LinePosToOffset::Fn(&LfOffsets, Lf, 1, 0), 3);

	assert_eq!(LinePosToOffset::Fn(&LfOffsets, Lf, 1, 1), 4);

	assert_eq!(LinePosToOffset::Fn(&LfOffsets, Lf, 1, 2), 5);

	// Out-of-range line falls back to EOF.
	assert_eq!(LinePosToOffset::Fn(&LfOffsets, Lf, 9, 0), 5);

	let Crlf = "ab\r\ncd";

	let CrlfOffsets = ComputeLineOffsets::Fn(Crlf);

	assert_eq!(CrlfOffsets, vec![0, 4]);

	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 0, 0), 0);

	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 0, 1), 1);

	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 0, 2), 2);

	// `\r` is not line text: columns 3+ clamp to the `\r` offset (2), not to
	// the offset after `\r` (3) or after `\n` (4).
	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 0, 3), 2);

	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 0, 99), 2);

	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 1, 0), 4);

	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 1, 1), 5);

	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 1, 2), 6);

	assert_eq!(LinePosToOffset::Fn(&CrlfOffsets, Crlf, 1, 99), 6);
}

/// A trailing CRLF produces an empty last line; a trailing lone `\r` is text.
#[test]
fn TrailingTerminators() {
	let Crlf = "a\r\n";

	let Offsets = ComputeLineOffsets::Fn(Crlf);

	assert_eq!(Offsets, vec![0, 3]);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Crlf, 0, 5), 1);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Crlf, 1, 0), 3);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Crlf, 1, 5), 3);

	let Lone = "a\r";

	let Offsets = ComputeLineOffsets::Fn(Lone);

	assert_eq!(Offsets, vec![0]);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Lone, 0, 1), 1);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Lone, 0, 2), 2);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Lone, 0, 99), 2);
}

/// Columns are UTF-16 code units while the returned offsets are UTF-8 bytes.
#[test]
fn Utf16ColumnsToByteOffsets() {
	let Source = "😀x\r\nz";

	let Offsets = ComputeLineOffsets::Fn(Source);

	// 😀 is 4 bytes / 2 UTF-16 units; x is 1; \r\n is 2.
	assert_eq!(Offsets, vec![0, 7]);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Source, 0, 0), 0);

	// A column inside the surrogate pair resolves to the next valid boundary.
	assert_eq!(LinePosToOffset::Fn(&Offsets, Source, 0, 1), 4);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Source, 0, 2), 4);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Source, 0, 3), 5);

	// Past the line end clamps to the `\r` offset (5), before the terminator.
	assert_eq!(LinePosToOffset::Fn(&Offsets, Source, 0, 4), 5);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Source, 0, 99), 5);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Source, 1, 0), 7);

	assert_eq!(LinePosToOffset::Fn(&Offsets, Source, 1, 1), 8);
}

use super::{
	ComputeLineOffsets::Fn as ComputeLineOffsets,
	LinePosToOffset::Fn as LinePosToOffset,
};
