//! # LibraryMountain::ApplicationState::DTO::MarkerSeverity: diagnostic severity levels
//!
//! ## Contract
//!
//! - `Error = 8`, `Warning = 4`, `Information = 2`, `Hint = 1`: numeric values
//!   match VS Code's marker severity wire values.
//!
//! ## Limits
//!
//! - Nothing at this level: a plain `#[repr(u32)]` enum; the numeric values are
//!   the wire contract.

/// Marker severity levels aligned with VS Code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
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
