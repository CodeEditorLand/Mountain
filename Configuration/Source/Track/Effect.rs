//! # Mountain::Track::Effect: effect creation and routing
//!
//! ## What this is
//!
//! Effect creation for Track with two siblings: `CreateEffectForRequest::Fn`
//! (central router, one domain sub-module per file) and
//! `MappedEffectType::MappedEffect` (typed result alias); no `pub use`
//! re-exports, callers spell the full path.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own effect
//!   routing.
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Typed effect result alias.
#[macro_use]
pub mod MappedEffectType;

/// Central effect router: maps method names to effect constructors.
pub mod CreateEffectForRequest;
