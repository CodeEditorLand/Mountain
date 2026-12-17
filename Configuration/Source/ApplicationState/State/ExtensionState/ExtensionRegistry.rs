//! # Mountain::ApplicationState::State::ExtensionState::ExtensionRegistry
//!
//! ## What this is
//!
//! Extension command-handle registry; callers spell
//! `ExtensionRegistry::ExtensionRegistry::Registry`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns the
//!   registry.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Extension registry container.
pub mod ExtensionRegistry;
