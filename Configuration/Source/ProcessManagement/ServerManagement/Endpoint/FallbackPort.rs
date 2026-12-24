//! # LibraryMountain::ProcessManagement::ServerManagement::Endpoint::FallbackPort: fallback port
//!
//! ## Contract
//!
//! - `Const`: fallback port when the picker fails.
//!
//! ## Limits
//!
//! - Loopback only.

/// Fallback port when the picker fails.
pub(super) const Const:u16 = 8129;
