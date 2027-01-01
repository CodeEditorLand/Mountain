//! # LibraryMountain::Binary::Host::DebugREPL::Enabled: flag predicate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when `DebugREPL` is `1`, `on`, `true` or `yes`
//!   (trimmed).
//!
//! ## Limits
//!
//! - Reads the process environment each call.

/// Whether the research-preview flag is on.
pub(in super::super) fn Fn() -> bool {

	matches!(
		Hosted::Environment::Read::String("DebugREPL")
			.as_deref()
			.map(str::trim),

		Some("1") | Some("on") | Some("true") | Some("yes")
	)
}
