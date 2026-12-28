//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::FileLocation: captured file path resolution mode
//!
//! ## Contract
//!
//! - `Enum`: the task matcher `fileLocation` setting (`autoDetect` default,
//!   `absolute`, `relative`, `search`), parsed case-sensitively from the
//!   matcher object and serialized back in the resolved definition report.
//! - `FromText(&str) -> Option<Enum>` accepts the VS Code schema spellings and
//!   rejects anything else; `AsText` returns the canonical schema spelling.
//!
//! ## Limits
//!
//! - `search` is resolved by the diagnostics publisher like `autoDetect`
//!   (workspace search is not modelled here).

/// Captured file path resolution mode of one resolved matcher.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Enum {

	/// Absolute paths pass through, relative paths resolve against the task
	/// cwd.
	#[default]
	AutoDetect,

	/// Captured text is treated as an absolute path.
	Absolute,

	/// Captured text always resolves against the task cwd.
	Relative,

	/// Search the workspace for the captured path before resolving it.
	Search,
}

impl Enum {

	/// Parses the matcher `fileLocation` schema value.
	pub fn FromText(Text:&str) -> Option<Self> {
		match Text {
			"autoDetect" => Some(Self::AutoDetect),

			"absolute" => Some(Self::Absolute),

			"relative" => Some(Self::Relative),

			"search" => Some(Self::Search),

			_ => None,
		}
	}

	/// Canonical schema spelling of this mode.
	pub fn AsText(self) -> &'static str {
		match self {
			Self::AutoDetect => "autoDetect",

			Self::Absolute => "absolute",

			Self::Relative => "relative",

			Self::Search => "search",
		}
	}
}
