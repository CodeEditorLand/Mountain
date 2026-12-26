//! # LibraryMountain::Binary::Main::AppLifecycle::Gate: Land customisation disable gate
//!
//! ## Contract
//!
//! - `IsLandDisabled() -> bool`: returns `true` when the `Disable` env var
//!   equals `true` (case-insensitive; matches the single-word env surface in
//!   `.env.Land.Diagnostics`). When enabled, Mountain skips:
//!   - `WindowEvent::CloseRequested` intercept (Cmd+W routes natively)
//!   - Cocoon + Air sidecar spawn
//!
//!   Code paths are NOT removed - just skipped at runtime so a clean
//!   `Disable=` env var (or `Disable=false`) restores stock behaviour.
//!
//! ## Limits
//!
//! - Reads the process environment on every call; no caching.
//!
//! Because: the disable switch must be reversible without a rebuild.

/// Master "disable Land customisations" gate. Returns `true` when the
/// `Disable` env var equals `true` (case-insensitive; matches the single-word
/// env surface in `.env.Land.Diagnostics`).
pub fn IsLandDisabled() -> bool {

	std::env::var(Common::Probe::Diagnostics::Disable::Variable_Disable::Const)
		.map(|Value| Value.eq_ignore_ascii_case("true"))
		.unwrap_or(false)
}
