//! # Mountain::Command: startup-registered commands
//!
//! ## What this is
//!
//! Commands registered at startup and dispatched via Tauri invoke handlers:
//! `Bootstrap`, `Registry` (generated from Knowledge.redb), `Composition` (the
//! build seam), `Relay` (UI command bridge, compiled only where the composition
//! provides `CommandRelay`), `Keybinding`, `LanguageFeature`,
//! `SourceControlManagement` and `TreeView`.
//!
//! ## What it refuses
//!
//! - `Relay` in headless builds: the module, trait, impl and `sky://` strings
//!   do not exist.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Bootstrap module.
pub mod Bootstrap;

/// Generated command registry (from Knowledge.redb).
pub mod Registry;

/// The composition seam: what this build carries.
pub mod Composition;

/// UI-side command bridge, composed as a capability.
///
/// Compiled only where the composition provides `CommandRelay`: in a headless
/// build the module, its trait, its impl and its `sky://` strings do not exist.
#[LandRail::when("Capability/CommandRelay")]
pub mod Relay;

/// Keybinding module.
pub mod Keybinding;

/// Languagefeature module.
pub mod LanguageFeature;

/// Sourcecontrolmanagement module.
pub mod SourceControlManagement;

/// Treeview module.
pub mod TreeView;
