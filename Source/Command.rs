//! Commands registered at startup and dispatched via Tauri invoke handlers.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Bootstrap module.
pub mod Bootstrap;

/// Generated command registry (from Knowledge.redb).
pub mod Registry;

/// UI-side command bridge, composed as a capability.
pub mod Relay;

/// Keybinding module.
pub mod Keybinding;

/// Languagefeature module.
pub mod LanguageFeature;

/// Sourcecontrolmanagement module.
pub mod SourceControlManagement;

/// Treeview module.
pub mod TreeView;
