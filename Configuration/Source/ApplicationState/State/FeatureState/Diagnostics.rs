//! # LibraryMountain::ApplicationState::State::FeatureState::Diagnostics: diagnostic feature state
//!
//! ## Contract
//!
//! - Declares `Diagnostics` and `Markers`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each feature
//!   slice.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Diagnostics;

pub mod Markers;
