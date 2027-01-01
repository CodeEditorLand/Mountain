//! # LibraryMountain::Binary::Host::DeepLink::Register::IsScheme: scheme name predicate
//!
//! ## Contract
//!
//! - `Fn(<Value>) -> bool`: true when the value starts with an ASCII letter and
//!   continues with ASCII alphanumerics or `+`, `-`, `.`; delegates to
//!   `Common::URI::Scheme::Validate::SchemeSyntax`.
//!
//! ## Limits
//!
//! - Grammar check only; does not verify OS support.

/// Whether `Value` is a valid URI scheme name.
pub(super) fn Fn(Value: &str) -> bool {
	Common::URI::Scheme::Validate::SchemeSyntax(Value)
}
