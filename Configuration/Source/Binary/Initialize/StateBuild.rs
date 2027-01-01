//! # LibraryMountain::Binary::Initialize::StateBuild: application state construction
//!
//! ## Contract
//!
//! - `Build::Fn(<Environment>) -> Result<ApplicationState, String>`: builds
//!   state with `StateBuildConfig::StateBuildConfiguration::default()`.
//! - `BuildWithConfig::Fn(<Environment>, <Config>) -> Result<ApplicationState,
//!   String>`: optionally validates capabilities, creates
//!   `ApplicationState::default()` and emits `Telemetry` spans when that
//!   feature is enabled.
//! - `BuildMinimal::Fn(<Handle>) -> Result<ApplicationState, String>` (test or
//!   `Test` feature only): returns default state and ignores the handle.
//!
//! ## Limits
//!
//! - Strict-mode validation never fails: `ValidateCapabilities::Fn` logs probe
//!   failures and returns `Ok(())` on every path, so the `Err` arm in
//!   `BuildWithConfig::Fn` is unreachable.
//! - `StateBuildConfig::StateBuildConfiguration::enable_snapshots` is not read
//!   by `BuildWithConfig::Fn`.
//! - `Cohesive mechanism:` `Build`, `BuildWithConfig`, `BuildMinimal`,
//!   `StateBuildConfig` and `ValidateCapabilities` share the state-build
//!   contract.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Configuration controlling how state is built.
pub mod StateBuildConfig;

/// Build state from the environment with the default config.
pub mod Build;

/// Build state with an explicit configuration.
pub mod BuildWithConfig;

/// Validate required capabilities before building state.
pub mod ValidateCapabilities;

/// Create minimal state for testing.
#[cfg(any(test, feature = "Test"))]
pub mod BuildMinimal;

/// Tests for `BuildMinimal` default-state behaviour.
#[cfg(test)]
mod Test;
