//! # LibraryMountain::ApplicationState::Internal::Recovery::RecoverState: recovery primitives
//!
//! ## Contract
//!
//! - `MUST` declare `RecoverStateWithBackoff`, `SafeStateOperationWithTimeout`
//!   and `ValidateAndCleanState`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each primitive.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Async retry of a recovery operation with exponential backoff.
pub mod RecoverStateWithBackoff;

/// Blocking state operation run off-thread with a hard timeout.
pub mod SafeStateOperationWithTimeout;

/// Filters a state map in place by a validator predicate.
pub mod ValidateAndCleanState;
