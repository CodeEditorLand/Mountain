//! # Mountain::ApplicationState::DTO::MarkerSeverity
//!
//! ## What this is
//!
//! Severity levels for diagnostic markers, compatible with VS Code's values:
//! `Error = 8`, `Warning = 4`, `Information = 2`, `Hint = 1`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum; the numeric values are the
//!   wire contract.

//! Marker severity levels (aligned with VS Code)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
/// Enumeration for marker severity.
pub enum MarkerSeverity {
	/// Something not allowed by the rules of a language
	Error = 8,

	/// Something suspicious but allowed
	Warning = 4,

	/// Something to inform about but not a problem
	Information = 2,

	/// Something to help improvement
	Hint = 1,
}
