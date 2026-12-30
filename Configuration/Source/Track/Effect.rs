//! # LibraryMountain::Track::Effect: effect creation and routing
//!
//! ## Contract
//!
//! - Declares `MappedEffectType` (typed effect result alias) and
//!   `CreateEffectForRequest` (central router).
//! - `MUST NOT` re-export child items: callers spell the full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own effect routing.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Typed effect result alias.
#[macro_use]
pub mod MappedEffectType;

/// Central effect router: maps method names to effect constructors.
pub mod CreateEffectForRequest;

/// SurfaceDescriptor projection of the generated EffectClaims rows.
pub mod SurfaceProjection;
