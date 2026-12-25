//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core: core MainThread registries
//!
//! ## Contract
//!
//! - Declares IDCounter, Registry, State.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each registry.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod IDCounter;

pub mod Registry;

pub mod State;
