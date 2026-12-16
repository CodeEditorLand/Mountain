//! # Mountain::Shim::Gate: the compile-time shim gates
//!
//! ## What this is
//!
//! Reads `TierShim` as the build script baked it (`env!("TierShim")`) and
//! answers one question per level.
//!
//! ## Shim levels
//!
//! | Level | Meaning |
//! |-------|---------|
//! | `None` | All shim code compiled out - zero overhead (default) |
//! | `Proxy` | Audit-only: observe service resolution, no redirect |
//! | `Replace` | Replace individual services with Land shims |
//! | `Own` | Land owns the InstantiationService container |
//! | `Preempt` | Land controls `BrowserMain.open()` entirely |
//!
//! ## What it refuses
//!
//! - A runtime decision: every answer is derived from one compile-time
//!   constant, so the shim level cannot drift from the tier the build declared.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Enabled;

pub mod Level;

pub mod Own;

pub mod Preempt;

pub mod Proxy;

pub mod Replace;

pub mod Tier;
