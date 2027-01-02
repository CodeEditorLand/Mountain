//! # LibraryMountain::ProcessManagement::ServerManagement::Endpoint::FallbackPort: fallback port when the picker fails
//!
//! ## Contract
//!
//! - `Const`: fallback port when the picker fails.
//!
//! ## Limits
//!
//! - Loopback only.

/// Fallback port when the picker fails.
pub(crate) const Const: u16 = 8129;
