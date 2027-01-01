//! # LibraryMountain::ApplicationState::DTO::Document::DocumentStateDTO: in-memory text document state
//!
//! ## Contract
//!
//! - `Create(<URI>, <LanguageIdentifier>, <Content>) ->
//!   Result<DocumentStateDTO, Error_Common::Enum>`: splits content into lines
//!   and detects EOL through `ApplicationState::Internal::TextProcessing::Fn`
//!   (upstream `PieceTreeTextBufferBuilder` majority-EOL selection and
//!   mixed-ending normalisation), and starts at version 1.
//! - `CreateUnsafe(...) -> Struct`: builds the DTO without validation from
//!   trusted fields.
//! - `GetText() -> String`: joins `Lines` with `EOL`.
//! - `ApplyChanges(<NewVersion>, <ChangesValue>, <IsDirtyAfterChange>) ->
//!   Result<ApplyOutcome, Error_Common::Enum>`: applies delta changes or a
//!   full-text string when `NewVersion` is newer, updating version and dirty
//!   state.
//! - `ToDTO() -> Result<Value, Error_Common::Enum>`: serialises the DTO to JSON
//!   (`uri`, `languageIdentifier`, `version`, `lines`, `eol`, `isDirty`,
//!   `isReadonly`, `encoding`, `versionIdentifier`).
//! - `IsReadonly` defaults to `false` and is updated by the document metadata
//!   operations; `Encoding` starts as `"utf8"`.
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
//! `Struct::ApplyChanges`. Implementation detail:
//! `ApplyDeltaChanges`, `PositionToOffset` and `CMP_Range_Position` are private
//! helpers used only by `ApplyChanges`.

/// The complete in-memory state of a single text document.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct DocumentDocumentStateDTO {
	/// The unique resource identifier for this document.
	#[serde(rename = "uri", alias = "uRI", with = "URLSerializationHelper")]
	pub URI: Url,

	/// The VS Code language identifier (e.g., "rust", "typescript").
	#[serde(skip_serializing_if = "String::is_empty")]
	pub LanguageIdentifier: String,

	/// The version number, incremented on each change from the client.
	pub Version: i64,

	/// The content of the document, split into lines.
	pub Lines: Vec<String>,

	/// The detected end-of-line sequence (e.g., `\n` or `\r\n`).
	#[serde(rename = "eol", alias = "eOL")]
	pub EOL: String,

	/// A flag indicating if the in-memory version has unsaved changes.
	pub IsDirty: bool,

	/// Whether the document is read-only (from disk permissions or the host).
	#[serde(default)]
	pub IsReadonly: bool,

	/// The detected file encoding (e.g., "utf8").
	pub Encoding: String,

	/// An internal version number, used for tracking changes within the host.
	pub VersionIdentifier: i64,
}

pub mod ApplyOutcome;

mod Support;

pub mod Create;

pub mod CreateUnsafe;

pub mod GetText;

pub mod ToDTO;

pub mod ApplyChanges;

#[cfg(test)]
mod Test;

use Common::{Error::Common as Error_Common, Utility::URLSerializationHelper};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::{
	ApplicationState::{
		DTO::Document::{
			RPCModelContentChangeDTO::DocumentRPCModelContentChangeDTORowType as RPCModelContentChangeDTO,
			RPCRangeDTO::DocumentRPCRangeDTORowType as RPCRangeDTO,
		},
		Internal::TextProcessing::Fn as AnalyzeTextLinesAndEOL,
	},
	dev_log,
};
