//! # LibraryMountain::Test::ReplSmoke::Support::Require: strict-skip predicate
//!
//! ## Contract
//!
//! - `Fn() -> bool`: true when `LAND_REPL_REQUIRE` is `1`, `on`, `true` or
//!   `yes` (trimmed), the same truthiness Mountain uses for `DebugREPL`.
//!
//! ## Limits
//!
//! - Reads the test process environment each call; unrelated to the app's
//!   environment.

/// Whether a missing REPL must fail instead of skip.
pub fn Fn() -> bool {
	matches!(
		std::env::var("LAND_REPL_REQUIRE")
			.ok()
			.as_deref()
			.map(str::trim),
		Some("1") | Some("on") | Some("true") | Some("yes")
	)
}
