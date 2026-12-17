//! # Mountain::ApplicationState::State: domain-specific state groups
//!
//! ## What this is
//!
//! Each child holds a slice of the overall application state: `WorkspaceState`
//! (folders, trust, active document), `ConfigurationState` (settings and
//! memento storage), `ExtensionState` (registry, providers, scanned
//! extensions), `FeatureState` (diagnostics, documents, terminals, webviews),
//! `UIState` (pending UI requests) and `ApplicationState` (container aggregating
//! all sub-states).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   state.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Workspace folder and trust management.
pub mod WorkspaceState;

/// Configuration and storage state.
pub mod ConfigurationState;

/// Extension management state: registry, provider registration, scanned
/// extensions.
pub mod ExtensionState;

/// Feature-specific state: diagnostics, documents, terminals, webviews,
/// markers, etc.
pub mod FeatureState;

/// User interface request state.
pub mod UIState;

/// Main ApplicationState container aggregating all sub-states.
pub mod ApplicationState;
