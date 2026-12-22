//! # LibraryMountain::ApplicationState::Internal::Recovery: state recovery
//!
//! ## Contract
//!
//! - `MUST` declare `RecoverState`, the namespace for state recovery
//!   primitives.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `RecoverState` owns validation,
//!   timeout and backoff recovery.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// State recovery primitives: validation, timeout and backoff.
pub mod RecoverState;
