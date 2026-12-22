//! # LibraryMountain::ApplicationState::State::ExtensionState: extension state sub-stores
//!
//! ## Contract
//!
//! - `MUST` declare `ExtensionRegistry`, `ProviderRegistration`,
//!   `ScannedExtensions` and `State`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the sub-stores
//!   and the composite container.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension registry state: commands, provider handles, scan paths and
/// proposed APIs.
pub mod ExtensionRegistry;

/// Language-provider registration state.
pub mod ProviderRegistration;

/// Discovered-extension manifest state.
pub mod ScannedExtensions;

/// Composite extension state container.
pub mod State;
