//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::ProblemMatchers::Data: accumulated capture data
//!
//! ## Contract
//!
//! - `Struct`: raw captured text for one in-flight problem (`file`, `location`,
//!   `line`, `column`, `endLine`, `endColumn`, `severity`, `code`, `message`),
//!   filled once per field across the patterns of a multi-line match.
//!
//! ## Limits
//!
//! - Holds unparsed strings; numeric and location parsing happens when the
//!   marker is built.

/// Raw captured text for one in-flight problem.
#[derive(Clone, Debug, Default)]
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task)

struct Struct
{

	/// Captured file path text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) File:
		Option<String>,

	/// Captured composite location text (`line,col,endLine,endColumn`).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Location:
		Option<String>,

	/// Captured start line text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Line:
		Option<String>,

	/// Captured start column text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Column:
		Option<String>,

	/// Captured end line text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) EndLine:
		Option<String>,

	/// Captured end column text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) EndColumn:
		Option<String>,

	/// Captured severity text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Severity:
		Option<String>,

	/// Captured problem code text.
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Code:
		Option<String>,

	/// Captured message text (lines joined with `\n`).
	pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) Message:
		Option<String>,
}
