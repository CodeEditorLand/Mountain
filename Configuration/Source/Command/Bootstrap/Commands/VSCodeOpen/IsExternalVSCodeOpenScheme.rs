//! # LibraryMountain::Command::Bootstrap::Commands::VSCodeOpen::IsExternalVSCodeOpenScheme: external open schemes
//!
//! ## Contract
//!
//! - `Fn(&str) -> bool`: true for the external schemes `vscode.open` sends to
//!   the OS opener; delegates to
//!   `Common::URI::Scheme::Capability::ExternalOpen` (the single authored
//!   scheme table) instead of a local list.
//! - `MUST` stay routed through the URI-scheme registry; there is no second
//!   external-scheme list in Sky or Mountain.
//!
//! ## Limits
//!
//! - Case-sensitive; the caller lowercases the scheme first.

/// External schemes `vscode.open` sends to the OS opener instead of the editor.
pub(in crate::Command::Bootstrap::Commands::VSCodeOpen) fn Fn(
	Scheme:&str,
) -> bool {

	Common::URI::Scheme::Capability::ExternalOpen(Scheme)
}
