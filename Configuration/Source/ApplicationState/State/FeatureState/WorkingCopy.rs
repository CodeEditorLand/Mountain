//! # Mountain::ApplicationState::State::FeatureState::WorkingCopy
//!
//! ## What this is
//!
//! Working copy state: untitled files, backup buffers and crash-recovery data
//! not yet saved to disk; it declares `WorkingCopyState` and holds no
//! definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `WorkingCopyState` owns
//!   backups.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Working copy state container.
pub mod WorkingCopyState;
