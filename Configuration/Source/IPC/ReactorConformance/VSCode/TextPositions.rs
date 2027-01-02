//! # LibraryMountain::IPC::ReactorConformance::VSCode::TextPositions: VS Code line-offset and position-to-offset oracles
//!
//! ## Contract
//!
//! - Suite name and family are `VSCode::TextPositions`.
//! - Exercises Mountain's public
//!   `VSCode::editor::common::core::text::positionToOffsetImpl::
//!   PositionOffsetTransformer::getOffset::{ComputeLineOffsets::Fn,
//!   LinePosToOffset::Fn}` helpers against expectations derived from
//!   `Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/core/text/
//!   positionToOffsetImpl.ts` (`_computeLineOffsets` at :97-113, `getOffset` at
//!   :115-118 and `_validatePosition` at :120-137, cited per check).
//! - A CRLF line ends before its `\r` (`positionToOffsetImpl.ts:105-109`), so a
//!   column past the line text clamps to the offset of `\r`; a lone `\r` is
//!   ordinary line text and only `\n` starts a new line.
//!
//! ## Limits
//!
//! - Mountain's helpers return UTF-8 byte offsets (Rust `str` indices), while
//!   VS Code returns UTF-16 code-unit offsets. ASCII cases are identical;
//!   non-ASCII cases assert the byte equivalent of the same line/column.
//! - Only line-start computation and position-to-offset resolution are
//!   asserted; `getPosition`, ranges and edits are not.
//! - Helper coordinates are zero-based (`Line`, `Character`); VS Code's
//!   `Position` is one-based and subtracts one in `getOffset`, so the expected
//!   offsets are unchanged.

/// Builds the `VSCode::TextPositions` behavioural suite.
pub fn Fn() -> Suite {
	let Family = "VSCode::TextPositions";

	let mut Checks: Vec<Check> = Vec::new();

	// Oracle: positionToOffsetImpl.ts:97-113 (`_computeLineOffsets` starts at
	// 0 and pushes the offset after every `\n`; only `\n` starts a line, so a
	// lone `\r` does not). Byte offsets are [0,7] for "😀x\r\nz" (UTF-8), the
	// byte equivalent of the same line starts.
	Checks.push(Verify(
		"line-starts-follow-lf-only",
		"VSCode::TextPositions::ComputeLineOffsets",
		Family,
		|| {
			assert_eq!(ComputeLineOffsets(""), vec![0]);

			assert_eq!(ComputeLineOffsets("abc"), vec![0]);

			assert_eq!(ComputeLineOffsets("a\nb\n"), vec![0, 2, 4]);

			assert_eq!(ComputeLineOffsets("\n"), vec![0, 1]);

			// A lone `\r` is not a line terminator.
			assert_eq!(ComputeLineOffsets("a\rb"), vec![0]);

			assert_eq!(ComputeLineOffsets("ab\r\ncd"), vec![0, 4]);

			assert_eq!(ComputeLineOffsets("a\r\n"), vec![0, 3]);

			assert_eq!(ComputeLineOffsets("😀x\r\nz"), vec![0, 7]);
		},
	));

	// Oracle: positionToOffsetImpl.ts:97-137 (`_computeLineOffsets` ends a
	// CRLF line at `i - 1`; `getOffset` returns `lineStart + column - 1`;
	// `_validatePosition` clamps a column past the line length to the line
	// end and an out-of-range line to EOF). Zero-based helper coordinates are
	// used with the same clamped offsets.
	Checks.push(Verify(
		"crlf-line-text-excludes-carriage-return",
		"VSCode::TextPositions::LinePosToOffset",
		Family,
		|| {
			let Lf = "ab\ncd";

			let LfOffsets = ComputeLineOffsets(Lf);

			assert_eq!(LfOffsets, vec![0, 3]);

			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 0, 0), 0);

			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 0, 1), 1);

			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 0, 2), 2);

			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 0, 99), 2);

			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 1, 0), 3);

			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 1, 1), 4);

			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 1, 2), 5);

			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 1, 99), 5);

			// Out-of-range line falls back to EOF.
			assert_eq!(LinePosToOffset(&LfOffsets, Lf, 9, 0), 5);

			let Crlf = "ab\r\ncd";

			let CrlfOffsets = ComputeLineOffsets(Crlf);

			assert_eq!(CrlfOffsets, vec![0, 4]);

			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 0, 0), 0);

			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 0, 1), 1);

			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 0, 2), 2);

			// `\r` is not line text: columns 3+ clamp to offset 2 (before the
			// `\r`), not to 3 (after `\r`) or 4 (after `\n`).
			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 0, 3), 2);

			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 0, 99), 2);

			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 1, 0), 4);

			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 1, 1), 5);

			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 1, 2), 6);

			assert_eq!(LinePosToOffset(&CrlfOffsets, Crlf, 1, 99), 6);

			// A trailing CRLF produces an empty last line; a trailing lone
			// `\r` is ordinary text.
			let Trailing = "a\r\n";

			let TrailingOffsets = ComputeLineOffsets(Trailing);

			assert_eq!(TrailingOffsets, vec![0, 3]);

			assert_eq!(LinePosToOffset(&TrailingOffsets, Trailing, 0, 5), 1);

			assert_eq!(LinePosToOffset(&TrailingOffsets, Trailing, 1, 0), 3);

			assert_eq!(LinePosToOffset(&TrailingOffsets, Trailing, 1, 5), 3);

			let Lone = "a\r";

			let LoneOffsets = ComputeLineOffsets(Lone);

			assert_eq!(LoneOffsets, vec![0]);

			assert_eq!(LinePosToOffset(&LoneOffsets, Lone, 0, 1), 1);

			assert_eq!(LinePosToOffset(&LoneOffsets, Lone, 0, 2), 2);

			assert_eq!(LinePosToOffset(&LoneOffsets, Lone, 0, 99), 2);

			// UTF-16 columns map to UTF-8 byte offsets: 😀 is 4 bytes and 2
			// UTF-16 code units; x is 1 byte/unit; `\r\n` is 2 bytes.
			let Emoji = "😀x\r\nz";

			let EmojiOffsets = ComputeLineOffsets(Emoji);

			assert_eq!(EmojiOffsets, vec![0, 7]);

			assert_eq!(LinePosToOffset(&EmojiOffsets, Emoji, 0, 0), 0);

			// A column inside the surrogate pair resolves to the next valid
			// character boundary.
			assert_eq!(LinePosToOffset(&EmojiOffsets, Emoji, 0, 1), 4);

			assert_eq!(LinePosToOffset(&EmojiOffsets, Emoji, 0, 2), 4);

			assert_eq!(LinePosToOffset(&EmojiOffsets, Emoji, 0, 3), 5);

			// Past the line end clamps to the `\r` offset (5), before the
			// terminator.
			assert_eq!(LinePosToOffset(&EmojiOffsets, Emoji, 0, 4), 5);

			assert_eq!(LinePosToOffset(&EmojiOffsets, Emoji, 0, 99), 5);

			assert_eq!(LinePosToOffset(&EmojiOffsets, Emoji, 1, 0), 7);

			assert_eq!(LinePosToOffset(&EmojiOffsets, Emoji, 1, 1), 8);
		},
	));

	Suite::new("VSCode::TextPositions", Family, Checks)
}

use Reactor::Conformance::Check::Check;
use Reactor::Conformance::Suite::Suite;

use crate::VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::{
	ComputeLineOffsets::Fn as ComputeLineOffsets,
	LinePosToOffset::Fn as LinePosToOffset,
};

use super::Check::Fn as Verify;
