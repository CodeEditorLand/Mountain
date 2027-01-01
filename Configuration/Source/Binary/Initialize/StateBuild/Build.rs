//! # LibraryMountain::Binary::Initialize::StateBuild::Build: default state build
//!
//! ## Contract
//!
//! - `Fn(<Environment>) -> Result<ApplicationState, String>`: builds state with
//!   `StateBuildConfig::StateBuildConfiguration::default()` through
//!   `BuildWithConfig::Fn`.
//!
//! ## Limits
//!
//! - Returns `Err` if strict capability validation fails (currently
//!   unreachable).

/// Build application state from the environment using
/// `StateBuildConfig::default()`.
///
/// # Errors
///
/// Returns `Err` if strict capability validation fails (currently unreachable;
/// see `ValidateCapabilities`).
pub fn Fn(
	Environment: MountainEnvironment,
) -> Result<ApplicationState, String> {
	BuildWithConfig::Fn(Environment, StateBuildConfig::default())
}

use super::{
	BuildWithConfig,
	StateBuildConfig::StateBuildConfiguration as StateBuildConfig,
};
use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	Environment::MountainEnvironment::MountainEnvironment,
};
