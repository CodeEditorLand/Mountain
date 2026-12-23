//! # LibraryMountain::ApplicationState::DTO::MarkerDataDTO: diagnostic marker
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

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::MarkerSeverity::MarkerSeverity;

/// Maximum message length for a marker
const MaxMarkerMessageLength:usize = 10_000;

/// Maximum source string length
const MaxSourceLength:usize = 256;

/// A single diagnostic marker, such as a compiler error or linter warning.
///
/// Compatible with VS Code's `IMarkerData` interface and used by the
/// Diagnostic service.
#[derive(Serialize, Deserialize, Debug, Clone, Default)]
#[serde(rename_all = "camelCase")]
pub struct MarkerDataDTO {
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
	#[serde(skip_serializing_if = "Option::is_none")]
	pub ModelVersionID:Option<u64>,

	/// Related diagnostic information
	#[serde(skip_serializing_if = "Option::is_none")]
	pub RelatedInformation:Option<Value>,

	/// Additional marker tags (deprecated, unnecessary)
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Tags:Option<Vec<u32>>,

	/// Ext-host id that reported the marker through
	/// `MainThreadDiagnostics.$changeMany` (`extHost0` for Land's single shared
	/// extension host); `None` for markers set by Mountain-native owners.
	/// Mirrors vanilla `IMarkerData.origin` so the ext-host mirror fan-out can
	/// omit markers owned by the reporting ext host.
	#[serde(skip_serializing_if = "Option::is_none")]
	pub Origin:Option<String>,
}

impl MarkerDataDTO {
	/// Creates a new `MarkerDataDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when the severity is 0 or above 8, the message exceeds
	/// 10,000 bytes, the start line is after the end line, or the start column
	/// is after the end column on the same line.
	pub fn New(
		Severity:u32,

		Message:String,

		StartLineNumber:u32,

		StartColumn:u32,

		EndLineNumber:u32,

		EndColumn:u32,
	) -> Result<Self, String> {
		// Validate severity range
		if Severity > 8 || Severity == 0 {
			return Err(
				"Invalid severity value: must be 1, 2, 4, or 8".to_string()
			);
		}

		// Validate message length
		if Message.len() > MaxMarkerMessageLength {
			return Err(format!(
				"Message exceeds maximum length of {} bytes",
				MaxMarkerMessageLength
			));
		}

		// Validate position consistency
		if StartLineNumber > EndLineNumber {
			return Err("Start line number cannot be greater than end line \
			            number"
				.to_string());
		}

		// Validate column consistency within same line
		if StartLineNumber == EndLineNumber && StartColumn > EndColumn {
			return Err("Start column cannot be greater than end column on \
			            the same line"
				.to_string());
		}

		Ok(Self {
			Code:None,
			EndColumn,
			EndLineNumber,
			Message,
			ModelVersionID:None,
			Origin:None,
			RelatedInformation:None,
			Severity,
			Source:None,
			StartColumn,
			StartLineNumber,
			Tags:None,
		})
	}

	/// Validates the marker's position data.
	///
	/// # Errors
	///
	/// Returns an error when the start line is after the end line, or the
	/// start column is after the end column on the same line.
	pub fn ValidatePosition(&self) -> Result<(), String> {
		if self.StartLineNumber > self.EndLineNumber {
			return Err("Start line number cannot be greater than end line \
			            number"
				.to_string());
		}

		if self.StartLineNumber == self.EndLineNumber
			&& self.StartColumn > self.EndColumn
		{
			return Err("Start column cannot be greater than end column on \
			            the same line"
				.to_string());
		}

		Ok(())
	}

	/// Sets the source with length validation.
	///
	/// # Errors
	///
	/// Returns an error when `Source` exceeds 256 bytes.
	pub fn SetSource(&mut self, Source:String) -> Result<(), String> {
		if Source.len() > MaxSourceLength {
			return Err(format!(
				"Source exceeds maximum length of {} bytes",
				MaxSourceLength
			));
		}

		self.Source = Some(Source);

		Ok(())
	}

	/// Gets the severity as a `MarkerSeverity` enum if valid; returns `None`
	/// for any other value.
	pub fn GetSeverity(&self) -> Option<MarkerSeverity> {
		match self.Severity {
			8 => Some(MarkerSeverity::Error),

			4 => Some(MarkerSeverity::Warning),

			2 => Some(MarkerSeverity::Information),

			1 => Some(MarkerSeverity::Hint),

			_ => None,
		}
	}

	/// Creates a simple error marker at a single 1-based position.
	pub fn Error(Message:String, LineNumber:u32, Column:u32) -> Self {
		Self {
			EndColumn:Column,

			EndLineNumber:LineNumber,

			Message,

			Severity:MarkerSeverity::Error as u32,

			StartColumn:Column,

			StartLineNumber:LineNumber,
			..Default::default()
		}
	}

	/// Creates a simple warning marker at a single 1-based position.
	pub fn Warning(Message:String, LineNumber:u32, Column:u32) -> Self {
		Self {
			EndColumn:Column,

			EndLineNumber:LineNumber,

			Message,

			Severity:MarkerSeverity::Warning as u32,

			StartColumn:Column,

			StartLineNumber:LineNumber,
			..Default::default()
		}
	}
}
