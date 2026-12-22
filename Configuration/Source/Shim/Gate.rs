//! # LibraryMountain::Shim::Gate: compile-time shim tier gates
//!
//! ## Contract
//!
//! - Schema index: declares `Enabled`, `Level`, `Own`, `Preempt`, `Proxy`,
//!   `Replace` and `Tier`; holds no definition of its own.
//! - `MUST` answer every gate from `Tier::Const`, the `env!("TierShim")` value
//!   baked at build time (mechanism: each child reads `super::Tier`).
//! - Refuses a runtime override of the shim level (mechanism: `env!`
//!   compile-time constant in `Tier`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the gate
//!   predicates and the baked constant.
//! - Does not choose the tier: `TierShim` comes from the build environment.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Whether any shim level other than `None` is active.
pub mod Enabled;

/// The baked shim level as a static string.
pub mod Level;

/// Whether Land owns the `InstantiationService` container (`Own` or `Preempt`).
pub mod Own;

/// Whether Land controls `BrowserMain.open()` entirely (`Preempt`).
pub mod Preempt;

/// Whether the audit-only `Proxy` level is active.
pub mod Proxy;

/// Whether service replacement is active (`Replace` or deeper).
pub mod Replace;

/// The baked `TierShim` constant.
pub mod Tier;
