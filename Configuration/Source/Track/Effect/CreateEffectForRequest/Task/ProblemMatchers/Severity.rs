//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Severity: problem severity classification
//!
//! ## Contract
//!
//! - `Enum`: `Error`, `Warning` and `Info`.
//! - `FromText(&str) -> Option<Enum>`: maps VS Code severity capture text
//!   (`error`/`err`/`E`, `warning`/`warn`/`W`, `info`/`hint`/`note`/`I`),
//!   case-insensitively.
//! - `AsText(&self) -> &'static str` and `MarkerSeverity(&self) -> u32`: the
//!   lowercase wire name and the VS Code marker severity (`8`/`4`/`2`).
//!
//! ## Limits
//!
//! - Unknown severity text returns `None`; the caller falls back to the
//!   matcher's default severity.

/// Problem severity classification.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)

enum Enum {

	/// An error (VS Code marker severity 8).
	Error,

	/// A warning (VS Code marker severity 4).
	Warning,

	/// An informational problem (VS Code marker severity 2).
	Info,
}

impl Enum {

	/// Maps severity capture text case-insensitively, or returns `None`.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn FromText(
		Text:&str,
	) -> Option<Self> {
		match Text.trim().to_ascii_lowercase().as_str() {
			"error" | "err" | "e" => Some(Self::Error),

			"warning" | "warn" | "w" => Some(Self::Warning),

			"info" | "i" | "hint" | "note" => Some(Self::Info),

			_ => None,
		}
	}

	/// Returns the lowercase wire name of the severity.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn AsText(
		&self,
	) -> &'static str {
		match self {
			Self::Error => "error",

			Self::Warning => "warning",

			Self::Info => "info",
		}
	}

	/// Returns the VS Code marker severity number for the severity.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) fn MarkerSeverity(
		&self,
	) -> u32 {
		match self {
			Self::Error => 8,

			Self::Warning => 4,

			Self::Info => 2,
		}
	}
}
