//! # Mountain::ApplicationState: shared state machine
//!
//! ## What this is
//!
//! Thread-safe state machine shared across all Mountain subsystems in three
//! tiers: `DTO` (serializable transfer objects), `Internal` (persistence,
//! recovery, scanning) and `State` (extension, feature, UI and workspace
//! state); wrapped in `Arc` and mutated via lock guards.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own state.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Serializable data transfer objects used for state persistence.
pub mod DTO;

/// State module.
pub mod State;

/// Internal services: extension scanning, path resolution, persistence,
/// recovery, serialization, and text processing.
pub mod Internal;
