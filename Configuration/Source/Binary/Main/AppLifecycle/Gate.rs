//! # LibraryMountain::Binary::Main::AppLifecycle::Gate: Land customisation disable gate
//!
//! ## Contract
//!
//! - `IsLandDisabled() -> bool`: returns `true` when the `Disable` env var is a
//!   truthy token (`Hosted::Text::Truthy`: `1`, `true`, `yes`, `on`, `enabled`,
//!   trimmed and ASCII case-insensitive). When enabled, Mountain skips:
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
/// `Disable` env var is truthy (`Hosted::Text::Truthy`).
pub fn IsLandDisabled() -> bool {

	Hosted::Environment::Read::String(
		Common::Probe::Diagnostics::Disable::Variable_Disable::Const,
	)
	.is_some_and(|Value| Hosted::Text::Truthy::Fn(&Value))
}
