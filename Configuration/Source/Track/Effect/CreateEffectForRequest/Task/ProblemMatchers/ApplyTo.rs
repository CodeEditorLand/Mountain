//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::ApplyTo: marker publication scope
//!
//! ## Contract
//!
//! - `Enum`: the task matcher `applyTo` setting (`allDocuments` default,
//!   `openDocuments`, `closedDocuments`), parsed from the matcher object and
//!   serialized back in the resolved definition report.
//! - `FromText(&str) -> Option<Enum>` accepts the VS Code schema spellings and
//!   rejects anything else; `AsText` returns the canonical schema spelling.
//!
//! ## Limits
//!
//! - The publication filter is applied by the diagnostics publisher; the
//!   matcher engine itself emits every captured problem regardless of scope.

/// Marker publication scope of one resolved matcher.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Enum {

	/// Publish markers for every resolved document.
	#[default]
	AllDocuments,

	/// Publish markers only for documents open in an editor.
	OpenDocuments,

	/// Publish markers only for documents that are not open in an editor.
	ClosedDocuments,
}

impl Enum {

	/// Parses the matcher `applyTo` schema value.
	pub fn FromText(Text:&str) -> Option<Self> {
		match Text {
			"allDocuments" => Some(Self::AllDocuments),

			"openDocuments" => Some(Self::OpenDocuments),

			"closedDocuments" => Some(Self::ClosedDocuments),

			_ => None,
		}
	}

	/// Canonical schema spelling of this scope.
	pub fn AsText(self) -> &'static str {
		match self {
			Self::AllDocuments => "allDocuments",

			Self::OpenDocuments => "openDocuments",

			Self::ClosedDocuments => "closedDocuments",
		}
	}

	/// Whether a marker for `URI` may be published given the open-document
	/// test.
	pub fn Allows(self, URI:&str, IsOpen:&dyn Fn(&str) -> bool) -> bool {
		match self {
			Self::AllDocuments => true,

			Self::OpenDocuments => IsOpen(URI),

			Self::ClosedDocuments => !IsOpen(URI),
		}
	}
}
