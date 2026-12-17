//! # Mountain::ApplicationState::Internal::Recovery::RecoverState
//!
//! ## What this is
//!
//! Composable primitives the recovery flow uses to clean corrupted state
//! without taking the runtime down: `ValidateAndCleanState::Fn` (predicate map
//! filter with warn-on-removal), `SafeStateOperationWithTimeout::Fn` (off-
//! thread blocking op with hard timeout) and `RecoverStateWithBackoff::Fn`
//! (async retry, 100 ms doubled per failure). Zero callers as of 2026-05-02.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   primitive.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Recoverstatewithbackoff module.
pub mod RecoverStateWithBackoff;

/// Safestateoperationwithtimeout module.
pub mod SafeStateOperationWithTimeout;

/// Validateandcleanstate module.
pub mod ValidateAndCleanState;
