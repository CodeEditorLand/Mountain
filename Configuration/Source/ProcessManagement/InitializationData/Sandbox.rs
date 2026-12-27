//! # LibraryMountain::ProcessManagement::InitializationData::Sandbox: Sky sandbox payload
//!
//! ## Contract
//!
//! - Declares the `ISandboxConfiguration` builder
//!   (`ConstructSandboxConfiguration`) and its language helpers
//!   (`SandboxLanguage`, `SandboxAvailableLanguages`).
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one builder or
//!   helper.

/// Builds the `ISandboxConfiguration` payload for Sky.
pub mod ConstructSandboxConfiguration;

/// Resolves the sandbox `appLanguage` from configuration and environment.
pub mod SandboxLanguage;

/// Builds the `nls.availableLanguages` label map.
pub mod SandboxAvailableLanguages;

/// Resolves the screen-reader accessibility-support signal for the sandbox.
pub mod SandboxAccessibilitySupport;
