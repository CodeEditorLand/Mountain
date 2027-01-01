//! # LibraryMountain::Binary::Initialize::StateBuild::StateBuildConfig: state build configuration
//!
//! ## Contract
//!
//! - `StateBuildConfiguration`: `strict_validation`, `enable_snapshots` and
//!   `verbose_logging` flags; `ImplDefault` selects strict/verbose logging in
//!   `Debug` builds and leaves `enable_snapshots` false.
//!
//! ## Limits
//!
//! - `enable_snapshots` is reserved and not read by `BuildWithConfig::Fn`.

/// Default state-build configuration.
pub mod ImplDefault;

/// Configuration controlling how `BuildWithConfig` constructs application
/// state.
#[derive(Debug)]
pub struct StateBuildConfiguration {
	/// Run `ValidateCapabilities` before building state.
	pub strict_validation: bool,

	/// Unused by `BuildWithConfig`; reserved on the config surface.
	pub enable_snapshots: bool,

	/// Log the build configuration through `dev_log!`.
	pub verbose_logging: bool,
}
