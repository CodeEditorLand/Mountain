//! # LibraryMountain::ProcessManagement::InitializationData::ExtensionHost: Cocoon extension-host payload
//!
//! ## Contract
//!
//! - Declares the `IExtensionHostInitData` builder
//!   (`ConstructExtensionHostInitializationData`) and its language helper
//!   (`ExtensionHostLanguage`).
//! - `MUST` keep each helper at its declared module path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one builder or
//!   helper.

/// Builds the `IExtensionHostInitData` payload for Cocoon.
pub mod ConstructExtensionHostInitializationData;

/// Resolves the extension-host `appLanguage`.
pub mod ExtensionHostLanguage;
