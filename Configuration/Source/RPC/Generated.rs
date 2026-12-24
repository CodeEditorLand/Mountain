//! # LibraryMountain::RPC::Generated: generated RPC surface tooling
//!
//! ## Contract
//!
//! - Declares `Dispatch`, `Family` and `Gate`, all gated behind
//!   `Water_Generated`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one generated
//!   surface concern.

/// Generated RPC surface classification adapter (gated behind
/// `Water_Generated`).
#[cfg(feature = "Water_Generated")]
pub mod Dispatch;

/// Generic `ExtHostRPC/<Shape>/$method` tile over the generated dispatch tables
/// (gated behind `Water_Generated`).
#[cfg(feature = "Water_Generated")]
pub mod Family;

/// Generated RPC route gate over dispatch rows, gap shapes, `Passthrough`
/// classification and silent nulls (gated behind `Water_Generated`).
#[cfg(feature = "Water_Generated")]
pub mod Gate;
