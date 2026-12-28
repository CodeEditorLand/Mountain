//! # LibraryMountain::ApplicationState::DTO::Marker::MarkerSeverity: diagnostic severity levels
//!
//! ## Contract
//!
//! - `Error = 8`, `Warning = 4`, `Information = 2`, `Hint = 1`: numeric values
//!   match VS Code's marker severity wire values.
//! - `Enum` is Common's diagnostic severity enum
//!   (`Common::Contract::Diagnostic::DTO::MarkerSeverity::Enum`), re-exported
//!   at Mountain's established module path so marker and severity share one
//!   owner.
//!
//! ## Limits
//!
//! - Nothing at this level: a plain `#[repr(u32)]` enum; the numeric values are
//!   the wire contract.
//!
//! Because: the marker severity values are part of the shared diagnostic
//! contract, not a Mountain-local enum.

pub use Common::Contract::Diagnostic::DTO::MarkerSeverity::Enum;
