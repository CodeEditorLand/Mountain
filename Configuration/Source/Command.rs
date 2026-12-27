//! # LibraryMountain::Command: startup-registered commands
//!
//! ## Contract
//!
//! - Declares the command children: `Bootstrap` (native command registration),
//!   `Registry` (generated command catalogue and routes from `Knowledge.redb`),
//!   `Composition` (the build seam), `Relay` (UI command bridge, compiled only
//!   where the composition provides `CommandRelay`), `Keybinding`,
//!   `LanguageFeature`, `SourceControlManagement` and `TreeView`.
//! - `MUST NOT` re-export child items: callers use the full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each surface.
//! - `Relay` does not exist in headless builds (module gated on
//!   `Capability/CommandRelay`).
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Native command registration: local commands, generated routes and
/// tree-view providers.
pub mod Bootstrap;

/// Generated command catalogue and route table from `Knowledge.redb`.
pub mod Registry;

/// Retained `setContext` keys replayed to the renderer on boot/reload.
pub mod ContextKeys;

/// The composition seam: the `Relay` type for this build.
pub mod Composition;

/// UI-side command bridge, composed as a capability.
///
/// Compiled only where the composition provides `CommandRelay`: in a headless
/// build the module, its trait, its impl and its `sky://` strings do not exist.
#[Rail::when("Capability/CommandRelay")]
pub mod Relay;

/// Tauri keybinding commands bridging Sky requests to the keybinding
/// registry.
pub mod Keybinding;

/// Tauri language-feature commands bridging Sky requests to the provider
/// registry.
pub mod LanguageFeature;

/// Tauri SCM commands bridging Sky requests to the SCM provider registry.
pub mod SourceControlManagement;

/// Tauri tree-view commands bridging Sky requests to the tree-view provider
/// registry.
pub mod TreeView;
