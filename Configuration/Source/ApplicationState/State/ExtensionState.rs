//! # Mountain::ApplicationState::State::ExtensionState
//!
//! ## What this is
//!
//! Extension-related state: three sub-stores (`ExtensionRegistry`,
//! `ProviderRegistration`, `ScannedExtensions`) plus the composite `State`
//! struct; callers spell the full sub-path.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own state.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension command-handle registry.
pub mod ExtensionRegistry;

/// Language-provider registration state.
pub mod ProviderRegistration;

/// Discovered-extension manifest state.
pub mod ScannedExtensions;

/// Composite extension state container.
pub mod State;
