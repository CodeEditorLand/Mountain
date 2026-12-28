//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Problem: emitted problem marker
//!
//! ## Contract
//!
//! - `Struct`: one matched problem marker (`owner`, `source`, `file`, `line`,
//!   `column`, `endLine`, `endColumn`, `message`, `severity`, `code`,
//!   `fileLocation`, `applyTo`).
//! - `ToJSON(&self) -> Value`: wire shape `{ owner, source, file, line, column,
//!   endLine, endColumn, message, severity, markerSeverity, code }` where
//!   `severity` is `error`/`warning`/`info` and `markerSeverity` is
//!   `8`/`4`/`2`.
//!
//! ## Limits
//!
//! - Holds no document URI; `file` is the captured path text and
//!   `fileLocation`/`applyTo` are the owning matcher's resolution and
//!   publication settings consumed by the diagnostics publisher.

/// One matched problem marker.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)

struct Struct
{

	/// Diagnostics owner.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Owner:
		String,

	/// Optional diagnostic source label.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Source:
		Option<String>,

	/// Captured file path text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) File:
		String,

	/// One-based start line (0 for file-only problems).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Line:
		u32,

	/// One-based start column (0 for file-only problems).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Column:
		u32,

	/// One-based end line.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) EndLine:
		u32,

	/// One-based end column.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) EndColumn:
		u32,

	/// Problem message.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Message:
		String,

	/// Resolved problem severity.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Severity:
		super::Severity::Enum,

	/// Optional problem code.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Code:
		Option<String>,

	/// Captured file path resolution mode of the owning matcher.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) FileLocation:
		super::FileLocation::Enum,

	/// Marker publication scope of the owning matcher.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) ApplyTo:
		super::ApplyTo::Enum,
}

impl Struct {

	/// Serializes the marker for the task execution state and end event.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn ToJSON(
		&self,
	) -> Value {
		json!({
			"code": self.Code,
			"column": self.Column,
			"endColumn": self.EndColumn,
			"endLine": self.EndLine,
			"file": self.File,
			"line": self.Line,
			"markerSeverity": self.Severity.MarkerSeverity(),
			"message": self.Message,
			"owner": self.Owner,
			"severity": self.Severity.AsText(),
			"source": self.Source,
		})
	}
}

use serde_json::{Value, json};
