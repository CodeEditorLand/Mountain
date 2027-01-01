//! # LibraryMountain::Environment::Runtime::TestProvider::TestControllerState: per-controller registration record
//!
//! ## Contract
//!
//! - `TestProviderTestControllerState` records one test controller:
//!   `ControllerIdentifier`, `Label`, `SideCarIdentifier`, `IsActive` and
//!   `SupportedTestTypes`, and is stored in
//!   `TestProviderState::StateTestProviderState::Controllers` keyed by
//!   `ControllerIdentifier`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain serializable data; it validates no
//!   identifiers and no test-type tags.

/// Registration record for a single test controller.
///
/// Stores the extension-provided identifier, user-facing label, owning
/// sidecar process, active flag, and a list of supported test type tags.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestProviderTestControllerState {
	/// Unique identifier for this controller (e.g. `"rust-analyzer"`).
	pub ControllerIdentifier: String,

	/// User-facing label shown in the Test Explorer panel.
	pub Label: String,

	/// Sidecar process that owns this controller, if any.
	pub SideCarIdentifier: Option<String>,

	/// Whether this controller is currently active.
	pub IsActive: bool,

	/// Test type tags this controller supports (e.g. `"unit"`,
	/// `"integration"`).
	pub SupportedTestTypes: Vec<String>,
}

use serde::{Deserialize, Serialize};
