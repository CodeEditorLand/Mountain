//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerDataDTO: diagnostic marker
//!
//! ## Contract
//!
//! - `New(<Severity>, <Message>, <StartLineNumber>, <StartColumn>,
//!   <EndLineNumber>, <EndColumn>) -> Result<MarkerDataDTO, String>`:
//!   constructs a marker with 1-based start/end positions and no source, code,
//!   model version, related information, tags or origin.
//! - `ValidatePosition() -> Result<(), String>`: checks that start precedes
//!   end, and on one line start column precedes end column.
//! - `SetSource(<Source>) -> Result<(), String>`: sets `Source` within 256
//!   bytes.
//! - `GetSeverity() -> Option<MarkerSeverity>`: maps 8/4/2/1 to
//!   `Error`/`Warning`/`Information`/`Hint`, otherwise `None`.
//! - `Error(<Message>, <LineNumber>, <Column>)` and `Warning(...) ->
//!   MarkerDataDTO`: build single-position markers.
//! - `MUST` keep `IMarkerData`-compatible camelCase fields with 1-based
//!   positions.
//! - Refuses severity 0 or above 8, a message over 10,000 bytes, a source over
//!   256 bytes, and an inverted position (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - `New` accepts severities 3, 5, 6 and 7 even though its error text names
//!   only 1, 2, 4 and 8; `GetSeverity` returns `None` for them.

/// A single diagnostic marker, such as a compiler error or linter warning.
///
/// Compatible with VS Code's `IMarkerData` interface and used by the
/// Diagnostic service.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Severity level of the marker
	pub Severity:u32,

	/// Human-readable diagnostic message
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Message:String,

	/// Start line number (1-based, mirrors workbench `IMarkerData`).
	pub StartLineNumber:u32,

	/// Start column number (1-based, mirrors workbench `IMarkerData`).
	pub StartColumn:u32,

	/// End line number (1-based).
	pub EndLineNumber:u32,

	/// End column number (1-based).
	pub EndColumn:u32,

	/// Diagnostic source (e.g., "typescript", "rustc")
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Source:Option<String>,

	/// Diagnostic code for quick fix lookup (string or object)
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Code:Option<Value>,

	/// Document version marker is associated with
	#[serde(
		rename = "modelVersionId",
		alias = "modelVersionID",
		skip_serializing_if = "Option::is_none"
	)]
	pub ModelVersionID:Option<u64>,

	/// Related diagnostic information
	#[serde(skip_serializing_if = "Option::is_none")]
	pub RelatedInformation:Option<Value>,

	/// Additional marker tags (deprecated, unnecessary)
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tags:Option<Vec<u32>>,

	/// Ext-host id that reported the marker through
	/// `MainThreadDiagnostics.$changeMany` (`extHost0` for Land's single
	/// shared extension host); `None` for markers set by Mountain-native
	/// owners. Mirrors vanilla `IMarkerData.origin` so the ext-host mirror
	/// fan-out can omit markers owned by the reporting ext host.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Origin:Option<String>,
}

mod MaxMarkerMessageLength;

mod MaxSourceLength;

pub mod New;

pub mod ValidatePosition;

pub mod SetSource;

pub mod GetSeverity;

pub mod Error;

pub mod Warning;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ApplicationState::DTO::Marker::MarkerSeverity::Enum as MarkerSeverity;

#[cfg(test)]
mod Test;
