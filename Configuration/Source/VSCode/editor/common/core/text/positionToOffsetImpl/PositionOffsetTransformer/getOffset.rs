//! # LibraryMountain::VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset: line-offset text position helpers
//!
//! ## Contract
//!
//! - `ComputeLineOffsets::Fn(<Source>) -> Vec<usize>`: byte offset of each line
//!   start; the result always has at least one entry (`[0]`).
//! - `LinePosToOffset::Fn(<LineOffsets>, <Source>, <Line>, <Character>) ->
//!   usize`: resolves a zero-based line and UTF-16 `Character` to an absolute
//!   byte offset; an out-of-range line returns `Source.len()`, and a character
//!   past the line end returns the line end. Like VS Code's
//!   `_computeLineOffsets`/`_validatePosition`, a CRLF line ends before its
//!   `\r` (so a character past the line clamps to the offset of `\r`), while a
//!   lone `\r` is ordinary line text.
//! - `Surface::Const`: `VSCode/editor/common/core/text/positionToOffsetImpl/
//!   PositionOffsetTransformer/getOffset` (upstream counterpart:
//!   `vs/editor/common/core/text/positionToOffsetImpl.ts`
//!   `PositionOffsetTransformer.getOffset` / `_computeLineOffsets`).
//! - Refuses out-of-range line/character with EOF or line end (mechanism: early
//!   `return`).
//!
//! ## Limits
//!
//! - Counts `Character` in UTF-16 code units, so a surrogate pair counts as
//!   two; a column that lands between the two halves of a surrogate pair
//!   resolves to the next valid UTF-8 character boundary (Rust byte offsets
//!   cannot address half a code point).
//! - Line-start offsets are byte offsets (Rust `str` indexing), not UTF-16
//!   indices as in the JavaScript original.

/// Line-start offset computation.
#[path = "getOffset/ComputeLineOffsets.rs"]
pub mod ComputeLineOffsets;

/// Position-to-offset resolution.
#[path = "getOffset/LinePosToOffset.rs"]
pub mod LinePosToOffset;

/// Surface id constant.
#[path = "getOffset/Surface.rs"]
pub mod Surface;

#[cfg(test)]
#[path = "getOffset/Test.rs"]
mod Test;
