//! # Mountain::ApplicationState::State::FeatureState::LifecyclePhase
//!
//! ## What this is
//!
//! Application boot-phase state; callers spell
//! `LifecyclePhase::LifecyclePhaseState::LifecyclePhaseState`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the child owns phases.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Application lifecycle phase state container.
pub mod LifecyclePhaseState;
