//! # LibraryMountain::Track::Effect::CreateEffectForRequest::FileSystem::Paths: path validation and conversion helpers
//!
//! ## Contract
//!
//! - Declares `RequireNonEmptyPath` and `LocalPathOf`.
//!
//! ## Limits
//!
//! - This router holds no logic; the leaves own empty-path validation and
//!   wire-path conversion.

/// Empty-path validator.
#[path = "Paths/RequireNonEmptyPath.rs"]
pub mod RequireNonEmptyPath;

/// Wire-path converter.
#[path = "Paths/LocalPathOf.rs"]
pub mod LocalPathOf;
