//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::Grove::Contract::ServiceTTLMs: service TTL
//!
//! ## Contract
//!
//! - `Const`: how long a registration stays alive without a heartbeat/update
//!   before the next registry command sweeps it.
//!
//! ## Limits
//!
//! - Milliseconds; private to `Grove`.

/// How long a registration stays alive without a heartbeat/update before the
/// next registry command sweeps it.
pub(in crate::IPC::WindServiceHandlers::ExtensionManagement::Grove) const Const:u64 = 5 * 60 * 1000;
