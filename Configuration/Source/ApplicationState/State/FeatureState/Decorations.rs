//! # Mountain::ApplicationState::State::FeatureState::Decorations
//!
//! ## What this is
//!
//! Editor decoration state; callers spell
//! `Decorations::DecorationsState::{DecorationData, DecorationsState}`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DecorationsState` owns
//!   decorations.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Decorations state container.
pub mod DecorationsState;
