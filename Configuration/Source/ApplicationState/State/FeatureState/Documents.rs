//! # Mountain::ApplicationState::State::FeatureState::Documents
//!
//! ## What this is
//!
//! Document state tracking open documents, metadata and in-memory content
//! buffers; it declares `DocumentState` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DocumentState` owns
//!   buffers.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Document state container.
pub mod DocumentState;
