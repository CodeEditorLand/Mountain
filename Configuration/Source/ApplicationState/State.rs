//! # LibraryMountain::ApplicationState::State: domain-specific state groups
//!
//! ## Contract
//!
//! - `MUST` declare `WorkspaceState`, `ConfigurationState`, `ExtensionState`,
//!   `FeatureState`, `UIState`, `TestProviderState` and `ApplicationState`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each state
//!   slice.
//!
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

/// Aggregate test-provider state: controller registry and active-runs map
/// behind a `tokio::sync::RwLock`.
pub mod TestProviderState;

/// Main ApplicationState container aggregating all sub-states.
pub mod ApplicationState;
