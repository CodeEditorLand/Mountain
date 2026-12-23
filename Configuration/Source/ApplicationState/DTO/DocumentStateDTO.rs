//! # LibraryMountain::ApplicationState::DTO::DocumentStateDTO: in-memory text document state
//!
//! ## Contract
//!
//! - `Create(<URI>, <LanguageIdentifier>, <Content>) ->
//!   Result<DocumentStateDTO, Error_Common::Enum>`: splits content into lines,
//!   detects EOL, and starts at version 1.
//! - `CreateUnsafe(...) -> DocumentStateDTO`: builds the DTO without validation
//!   from trusted fields.
//! - `GetText() -> String`: joins `Lines` with `EOL`.
//! - `ApplyChanges(<NewVersion>, <ChangesValue>, <IsDirtyAfterChange>) ->
//!   Result<ApplyOutcome, Error_Common::Enum>`: applies delta changes or a
//!   full-text string when `NewVersion` is newer, updating version and dirty
//!   state.
//! - `ToDTO() -> Result<Value, Error_Common::Enum>`: serialises the DTO to
//!   JSON (`uri`, `languageIdentifier`, `version`, `lines`, `eol`, `isDirty`,
//!   `isReadonly`, `encoding`, `versionIdentifier`).
//! - `IsReadonly` defaults to `false` and is updated by the document
//!   metadata operations; `Encoding` starts as `"utf8"`.
//! - `ApplyOutcome::ShouldNotify() -> bool`: true only for `Applied`.
//! - `MUST` ignore changes with `NewVersion <= Version` as `Stale` without
//!   modifying the document.
//! - `MUST` cap documents at 1,000,000 lines, lines at 100,000 bytes and
//!   language identifiers at 128 bytes.
//! - Refuses an empty URI, overlong language identifier, over-limit content and
//!   a `ChangesValue` that is neither a change array nor a string (mechanism:
//!   `Result` with `Error_Common::Enum`).
//!
//! ## Limits
//!
//! - `ApplyDeltaChanges` skips out-of-range or inverted deltas after logging;
//!   it does not fail the change. Single-line, newline-free deltas are applied
//!   line-locally; multi-line deltas join and re-split the document.
//! - `CreateUnsafe` performs no validation.
//!
//! Cohesive mechanism: `ApplyOutcome` is the result type of
//! `DocumentStateDTO::ApplyChanges`. Implementation detail:
//! `ApplyDeltaChanges`, `PositionToOffset` and `CMP_Range_Position` are private
//! helpers used only by `ApplyChanges`.

use bbtree::unsync::BBTreeMap;
use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::{
	ApplicationState::Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	dev_log,
};
use super::{
	RPCModelContentChangeDTO::RPCModelContentChangeDTO,
	RPCRangeDTO::RPCRangeDTO,
};

/// Maximum line count for a document to prevent memory exhaustion
const MaxDocumentLines:usize = 1_000_000;

/// Maximum line length to prevent line-based denial of service
const MaxLineLength:usize = 100_000;

/// Maximum language identifier string length
const MaxLanguageIDLength:usize = 128;

/// The complete in-memory state of a single text document.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DocumentStateDTO {
	/// The unique resource identifier for this document.
	#[serde(rename = "uri", with = "URLSerializationHelper")]
	pub URI:Url,

	/// The VS Code language identifier (e.g., "rust", "typescript").
	#[serde(skip_serializing_if = "String::is_empty")]
	pub LanguageIdentifier:String,

	/// The version number, incremented on each change from the client.
	pub Version:i64,

	/// The content of the document, split into lines.
	pub Lines:Vec<String>,

	/// The detected end-of-line sequence (e.g., `\n` or `\r\n`).
	#[serde(rename = "eol")]
	pub EOL:String,

	/// A flag indicating if the in-memory version has unsaved changes.
	pub IsDirty:bool,

	/// Whether the document is read-only (from disk permissions or the host).
	#[serde(default)]
	pub IsReadonly:bool,

	/// The detected file encoding (e.g., "utf8").
	pub Encoding:String,

	/// An internal version number, used for tracking changes within the host.
	pub VersionIdentifier:i64,
}

/// The outcome of applying a set of changes to a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplyOutcome {
	/// The changes were newer than the stored version and have been applied.
	Applied,

	/// The changes were at or behind the stored version and were ignored.
	Stale,
}

impl ApplyOutcome {
	/// Whether a change with this outcome should be forwarded to Cocoon.
	/// A stale change carries no new content, so nothing is sent.
	pub fn ShouldNotify(&self) -> bool { matches!(self, Self::Applied) }
}

impl DocumentStateDTO {
	/// Creates a new `DocumentStateDTO` from its initial content with
	/// validation.
	///
	/// # Errors
	///
	/// Returns `Error::Common::Enum` if the URI is empty, the language
	/// identifier exceeds 128 bytes, the document exceeds 1,000,000 lines, or
	/// any line exceeds 100,000 bytes.
	pub fn Create(
		URI:Url,

		LanguageIdentifier:Option<String>,

		Content:String,
	) -> Result<Self, Error_Common::Enum> {
		// Validate URI is not empty
		if URI.as_str().is_empty() {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"URI".into(),
				Reason:"URI cannot be empty".into(),
			});
		}

		let LanguageID =
			LanguageIdentifier.unwrap_or_else(|| "plaintext".to_string());

		// Validate language identifier length
		if LanguageID.len() > MaxLanguageIDLength {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"LanguageIdentifier".into(),
				Reason:format!(
					"Language identifier exceeds maximum length of {} bytes",
					MaxLanguageIDLength
				),
			});
		}

		let (Lines, EOL) = AnalyzeTextLinesAndEOL(&Content);

		// Validate document line count
		if Lines.len() > MaxDocumentLines {
			return Err(Error_Common::Enum::InvalidArgument {
				ArgumentName:"Content".into(),
				Reason:format!(
					"Document exceeds maximum line count of {}",
					MaxDocumentLines
				),
			});
		}

		// Validate individual line lengths
		for (Index, Line) in Lines.iter().enumerate() {
			if Line.len() > MaxLineLength {
				return Err(Error_Common::Enum::InvalidArgument {
					ArgumentName:"Content".into(),
					Reason:format!(
						"Line {} exceeds maximum length of {} bytes",
						Index + 1,
						MaxLineLength
					),
				});
			}
		}

		Ok(Self {
			EOL,

			Encoding:"utf8".to_string(),

			IsDirty:false,

			IsReadonly:false,

			LanguageIdentifier:LanguageID,

			Lines,

			URI,

			Version:1,

			VersionIdentifier:1,
		})
	}

	/// Creates a new `DocumentStateDTO` without validation for internal use.
	/// This should only be called with trusted data sources.
	pub fn CreateUnsafe(
		URI:Url,

		LanguageIdentifier:String,

		Lines:Vec<String>,

		EOL:String,

		IsDirty:bool,

		Encoding:String,

		Version:i64,

		VersionIdentifier:i64,
	) -> Self {
		Self {
			EOL,

			Encoding,

			IsDirty,

			IsReadonly:false,

			LanguageIdentifier,

			Lines,

			URI,

			Version,

			VersionIdentifier,
		}
	}

	/// Reconstructs the full text content of the document from its lines.
	pub fn GetText(&self) -> String { self.Lines.join(&self.EOL) }

	/// Converts the struct to a `serde_json::Value`, useful for notifications.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::SerializationError` when serialisation
	/// fails.
	pub fn ToDTO(&self) -> Result<Value, Error_Common::Enum> {
		serde_json::to_value(self).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:Error.to_string(),
			}
		})
	}

	/// Applies a set of changes to the document, as either a full-text
	/// replacement or a collection of delta changes.
	///
	/// # Errors
	///
	/// Returns `Error_Common::Enum::InvalidArgument` when `ChangesValue` is
	/// neither a change array nor a string.
	pub fn ApplyChanges(
		&mut self,

		NewVersion:i64,

		ChangesValue:&Value,

		IsDirtyAfterChange:bool,
	) -> Result<ApplyOutcome, Error_Common::Enum> {
		// Ignore stale changes: the caller must not forward them.
		if NewVersion <= self.Version {
			return Ok(ApplyOutcome::Stale);
		}

		// Attempt to deserialize as an array of delta changes first. Borrowing
		// the value avoids cloning the whole change payload on every delta.
		match Vec::<RPCModelContentChangeDTO>::deserialize(ChangesValue) {
			Ok(RPCChange) => {
				dev_log!(
					"model",
					"applying {} delta change(s) to document {}",
					RPCChange.len(),
					self.URI
				);

				self.Lines =
					ApplyDeltaChanges(&self.Lines, &self.EOL, &RPCChange);
			},

			_ => {
				match ChangesValue.as_str() {
					Some(FullText) => {
						// If it's not deltas, check if it's a full text
						// replacement.
						let (NewLines, NewEOL) =
							AnalyzeTextLinesAndEOL(FullText);

						self.Lines = NewLines;

						self.EOL = NewEOL;
					},

					_ => {
						return Err(Error_Common::Enum::InvalidArgument {
							ArgumentName:"ChangesValue".into(),

							Reason:format!(
								"Invalid change format for {}: expected \
								 string or RPCModelContentChangeDTO array.",
								self.URI
							),
						});
					},
				}
			},
		}

		// Update metadata after changes have been applied.
		self.Version = NewVersion;

		self.VersionIdentifier += 1;

		// The workbench already knows whether the model is dirty after this
		// change (an undo back to the saved state is not), so take its answer
		// rather than assuming every change dirties the document.
		self.IsDirty = IsDirtyAfterChange;

		Ok(ApplyOutcome::Applied)
	}
}

/// Applies delta changes to the document text and returns the updated lines.
///
/// Single-line edits whose replacement text has no line break are applied
/// directly to cloned lines, avoiding a full `join`/re-split on every
/// keystroke. Multi-line edits join the document, sort changes in reverse
/// start order so earlier edits do not shift later offsets, convert
/// line/column positions to byte offsets, apply each delete-and-insert, and
/// split the result back into lines. Invalid or out-of-range ranges are logged
/// and skipped.
fn ApplyDeltaChanges(
	Lines:&[String],

	EOL:&str,

	RPCChange:&[RPCModelContentChangeDTO],
) -> Vec<String> {
	// If no changes, return original lines without touching the text.
	if RPCChange.is_empty() {
		return Lines.to_vec();
	}

	// Line-local fast path: every edit stays on one existing line and inserts
	// no newline, so the line vector's shape does not change.
	let IsLineLocal = RPCChange.iter().all(|Change| {
		Change.Range.StartLineNumber == Change.Range.EndLineNumber
			&& Change.Range.StartLineNumber < Lines.len()
			&& !Change.Text.contains('\n')
			&& !Change.Text.contains('\r')
	});

	if IsLineLocal {
		return ApplyLineLocalChanges(Lines, RPCChange);
	}

	// Join lines into full text for offset-based manipulation
	let mut ResultText = Lines.join(EOL);

	// Sort changes in reverse order of position to prevent offset corruption
	// When applying multiple changes, earlier changes shift positions for later
	// changes. By applying from end to beginning, all offsets remain valid.
	let mut SortedChanges:Vec<&RPCModelContentChangeDTO> =
		RPCChange.iter().collect();

	SortedChanges.sort_by(|a, b| CMP_Range_Position(&b.Range, &a.Range));

	// Apply each change to the text
	for Change in SortedChanges {
		// Convert (line, column) to byte offset
		let StartOffset = PositionToOffset(
			&ResultText,
			EOL,
			&Change.Range.StartLineNumber,
			&Change.Range.StartColumn,
		);

		let EndOffset = PositionToOffset(
			&ResultText,
			EOL,
			&Change.Range.EndLineNumber,
			&Change.Range.EndColumn,
		);

		// Validate offsets
		if StartOffset > EndOffset {
			dev_log!(
				"model",
				"error: invalid range: start ({}) > end ({}) for text length \
				 {}",
				StartOffset,
				EndOffset,
				ResultText.len()
			);

			continue;
		}

		let TextLength = ResultText.len();

		if StartOffset > TextLength || EndOffset > TextLength {
			dev_log!(
				"model",
				"error: out of bounds: start ({}) or end ({}) exceeds text \
				 length {}",
				StartOffset,
				EndOffset,
				TextLength
			);

			continue;
		}

		// Remove old text and insert new text
		// Safe slice operation: validated offsets above
		let OldText = ResultText.as_bytes();

		ResultText = String::from_utf8_lossy(
			&[
				&OldText[..StartOffset],
				Change.Text.as_bytes(),
				&OldText[EndOffset..],
			]
			.concat(),
		)
		.into_owned();
	}

	// Re-split the result into lines
	AnalyzeTextLinesAndEOL(&ResultText).0
}

/// Applies line-local deltas by editing cloned lines in place.
///
/// Changes are grouped per line and applied in reverse column order so an
/// earlier edit on the same line does not shift the columns of a later one.
fn ApplyLineLocalChanges(
	Lines:&[String],

	RPCChange:&[RPCModelContentChangeDTO],
) -> Vec<String> {
	let mut Result = Lines.to_vec();

	let mut ByLine:BBTreeMap<usize, Vec<&RPCModelContentChangeDTO>> =
		BBTreeMap::new();

	for Change in RPCChange {
		ByLine.entry(Change.Range.StartLineNumber).or_default().push(Change);
	}

	for (LineNumber, mut Changes) in ByLine {
		let Line = &mut Result[LineNumber];

		Changes.sort_by(|a, b| b.Range.StartColumn.cmp(&a.Range.StartColumn));

		for Change in Changes {
			let Start = CharColumnToByteOffset(Line, Change.Range.StartColumn);

			let End = CharColumnToByteOffset(Line, Change.Range.EndColumn);

			if Start > End || End > Line.len() {
				dev_log!(
					"model",
					"error: invalid line-local range on line {}: start ({}) > \
					 end ({}) or beyond line length {}",
					LineNumber,
					Start,
					End,
					Line.len()
				);

				continue;
			}

			Line.replace_range(Start..End, &Change.Text);
		}
	}

	Result
}

/// Converts a 0-based character column into a byte offset within one line.
fn CharColumnToByteOffset(Line:&str, Column:usize) -> usize {
	Line.char_indices().nth(Column).map_or(Line.len(), |(Offset, _)| Offset)
}

/// Converts line/column position to byte offset in text.
/// VSCode LSP uses 0-based line numbers and 0-based column numbers.
/// This function matches that convention.
fn PositionToOffset(
	Text:&str,

	EOL:&str,

	LineNumber:&usize,

	Column:&usize,
) -> usize {
	let Lines:Vec<&str> = Text.split(EOL).collect();

	let EOLLength = EOL.len();

	let mut Offset = 0;

	// Add length of all preceding lines plus their EOL markers
	for LineIndex in 0..*LineNumber {
		if LineIndex < Lines.len() {
			Offset += Lines[LineIndex].len() + EOLLength;
		}
	}

	// Add column offset within the current line
	if *LineNumber < Lines.len() {
		Offset += CharColumnToByteOffset(Lines[*LineNumber], *Column);
	}

	Offset
}

/// Compares two RPC ranges to determine their order in the document.
/// Returns negative if a comes before b, zero if equal, positive if a comes
/// after b.
fn CMP_Range_Position(A:&RPCRangeDTO, B:&RPCRangeDTO) -> std::cmp::Ordering {
	A.StartLineNumber
		.cmp(&B.StartLineNumber)
		.then_with(|| A.StartColumn.cmp(&B.StartColumn))
}

#[cfg(test)]
mod Test {
	use serde_json::json;

	use super::*;

	/// A change at or behind the stored version is `Stale`, leaves the
	/// document untouched, and must not be forwarded to Cocoon.
	#[test]
	fn stale_change_is_stale_and_not_notified() {
		let mut Document = DocumentStateDTO::Create(
			Url::parse("file:///test/stale.txt").unwrap(),
			None,
			"alpha\nbeta".to_string(),
		)
		.unwrap();

		let Outcome = Document
			.ApplyChanges(Document.Version, &json!("gamma"), true)
			.unwrap();

		assert_eq!(Outcome, ApplyOutcome::Stale);

		assert!(!Outcome.ShouldNotify());

		assert_eq!(Document.GetText(), "alpha\nbeta");

		assert_eq!(Document.Version, 1);
	}

	/// The dirty flag arrives with the change and must survive the DTO: a
	/// clean edit reports clean, and an undo back to the saved state reports
	/// clean again.
	#[test]
	fn document_state_tracks_dirty_state_from_change_flags() {
		let mut Document = DocumentStateDTO::Create(
			Url::parse("file:///test/dirty.txt").unwrap(),
			None,
			"alpha".to_string(),
		)
		.unwrap();

		assert!(!Document.IsDirty);

		assert_eq!(
			Document.ApplyChanges(2, &json!("alpha"), false).unwrap(),
			ApplyOutcome::Applied
		);

		assert!(!Document.IsDirty);

		assert_eq!(
			Document.ApplyChanges(3, &json!("alpha beta"), true).unwrap(),
			ApplyOutcome::Applied
		);

		assert!(Document.IsDirty);

		assert_eq!(
			Document.ApplyChanges(4, &json!("alpha"), false).unwrap(),
			ApplyOutcome::Applied
		);

		assert!(!Document.IsDirty);
	}

	/// Single-line deltas take the line-local path and multi-line deltas the
	/// join/re-split path; both must produce the same expected lines.
	#[test]
	fn delta_changes_apply_line_local_and_multiline() {
		let mut Document = DocumentStateDTO::Create(
			Url::parse("file:///test/delta.txt").unwrap(),
			None,
			"alpha\nbeta\ngamma".to_string(),
		)
		.unwrap();

		assert_eq!(
			Document
				.ApplyChanges(
					2,
					&json!([{
						"range": {
							"endColumn": 4,
							"endLineNumber": 1,
							"startColumn": 0,
							"startLineNumber": 1
						},
						"text": "BETA"
					}]),
					true
				)
				.unwrap(),
			ApplyOutcome::Applied
		);

		assert_eq!(Document.Lines, vec!["alpha", "BETA", "gamma"]);

		assert_eq!(
			Document
				.ApplyChanges(
					3,
					&json!([{
						"range": {
							"endColumn": 4,
							"endLineNumber": 1,
							"startColumn": 5,
							"startLineNumber": 0
						},
						"text": "\nX"
					}]),
					true
				)
				.unwrap(),
			ApplyOutcome::Applied
		);

		assert_eq!(Document.Lines, vec!["alpha", "X", "gamma"]);
	}
}
