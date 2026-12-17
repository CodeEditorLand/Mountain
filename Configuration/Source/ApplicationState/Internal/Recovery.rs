//! # Mountain::ApplicationState::Internal::Recovery: state recovery
//!
//! ## What this is
//!
//! State validation, error recovery with exponential backoff and
//! timeout-protected state operations; it declares `RecoverState` and holds no
//! definition of its own.
//!
//! ## What it refuses
//!
//! - Invalid state: validation rejects it before recovery runs.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// State recovery with validation, backoff, and timeout.
pub mod RecoverState;
