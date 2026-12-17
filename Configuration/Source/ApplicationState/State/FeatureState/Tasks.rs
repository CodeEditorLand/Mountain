//! # Mountain::ApplicationState::State::FeatureState::Tasks: task feature state
//!
//! ## What this is
//!
//! Tracks running and completed tasks; it declares `TaskExecutionState` and
//! holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `TaskExecutionState` owns
//!   task tracking.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Task execution state container.
pub mod TaskExecutionState;
