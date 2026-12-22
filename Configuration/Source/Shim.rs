//! # LibraryMountain::Shim: deep-hook interception layer
//!
//! ## Contract
//!
//! - Schema index: declares `Gate`, `NativeBus` and `SwallowMap`; holds no
//!   definition of its own.
//! - `MUST NOT` report any shim active when the baked tier is `None`
//!   (mechanism: `Gate::Enabled` compares `Tier::Const` against `"None"`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the gate,
//!   routing and handler logic.
//! - Does not choose the tier: `TierShim` is read at compile time with `env!`,
//!   which fails compilation when unset.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Compile-time predicates over the baked `TierShim` level.
pub mod Gate;

/// Direct Rust handlers for IPC methods redirected to Mountain.
pub mod NativeBus;

/// Ordered rule table deciding whether an IPC method is swallowed, passed
/// through or redirected.
pub mod SwallowMap;
