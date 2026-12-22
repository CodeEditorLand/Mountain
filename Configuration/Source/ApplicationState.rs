//! # LibraryMountain::ApplicationState: shared state machine
//!
//! ## Contract
//!
//! - `MUST` expose the state tiers as child modules: `DTO` (serializable
//!   transfer objects), `State` (extension, feature, UI and workspace state)
//!   and `Internal` (persistence, recovery, scanning, path resolution,
//!   serialization and text processing).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DTO`, `State` and `Internal` own
//!   the state types and behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Serializable data transfer objects used for state persistence.
pub mod DTO;

/// Application state tiers: extension, feature, UI and workspace state.
pub mod State;

/// Internal services: extension scanning, path resolution, persistence,
/// recovery, serialization, and text processing.
pub mod Internal;
