//! # LibraryMountain::ApplicationState::DTO::Document::RPCRangeDTO: line/column range
//!
//! ## Contract
//!
//! - `New(<StartLineNumber>, <StartColumn>, <EndLineNumber>, <EndColumn>) ->
//!   Result<RPCRangeDTO, String>`: validates and builds a 0-based range.
//! - `IsEmpty() -> bool`: true when start equals end.
//! - `Position(<LineNumber>, <Column>) -> Result<Struct, String>` and
//!   `LineRange(<LineNumber>, <StartColumn>, <EndColumn>) ->
//!   Result<RPCRangeDTO, String>`: build empty-point and single-line ranges
//!   through `New`.
//! - `MUST` deserialise camelCase `startLineNumber`, `startColumn`,
//!   `endLineNumber` and `endColumn`.
//! - Refuses line or column values over 1,000,000, a start line after the end
//!   line, and a start column after the end column on one line (mechanism:
//!   `Result` with `String`).
//!
//! ## Limits
//!
//! - Deserialise-only: the type does not implement `Serialize`.

/// A line and column-based range in a text document, compatible with VS Code
/// LSP position/range definitions.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DocumentRPCRangeDTORowType {
	/// Start line number (0-based)
	pub StartLineNumber: usize,

	/// Start column number (0-based)
	pub StartColumn: usize,

	/// End line number (0-based)
	pub EndLineNumber: usize,

	/// End column number (0-based)
	pub EndColumn: usize,
}

mod MaxLineNumber;

mod MaxColumnNumber;

pub mod New;

pub mod IsEmpty;

pub mod Position;

pub mod LineRange;

use serde::Deserialize;
