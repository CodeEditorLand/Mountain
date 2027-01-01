//! # LibraryMountain::Binary::Initialize::StateBuild::BuildMinimal: minimal test state
//!
//! ## Contract
//!
//! - `Fn(<Handle>) -> Result<ApplicationState, String>`: ignores the handle and
//!   returns `ApplicationState::default()`; available only under `cfg(test)` or
//!   the `Test` feature (gate at the module declaration).
//!
//! ## Limits
//!
//! - No environment is created or validated.

/// Create minimal state for testing (reduced requirements).
///
/// Ignores `_app_handle` and returns `ApplicationState::default()`; available
/// only under `cfg(test)` or the `Test` feature.
pub fn Fn<Handle>(_app_handle:Handle) -> Result<ApplicationState, String> {

	dev_log!("lifecycle", "[StateBuild] Creating minimal test state");

	// Create minimal ApplicationState for tests (no environment needed)
	// The environment is created later in the actual application lifecycle

	Ok(ApplicationState::default())
}

use crate::{
	ApplicationState::State::ApplicationState::StateApplicationState as ApplicationState,
	dev_log,
};
