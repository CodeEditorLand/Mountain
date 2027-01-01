//! # LibraryMountain::ProcessManagement::ServerManagement::Endpoint::URL: server URL
//!
//! ## Contract
//!
//! - `Fn(Port) -> String`: server URL for `Port`.
//!
//! ## Limits
//!
//! - Loopback IPv4 only.

/// Server URL for `Port`.
pub fn Fn(Port: u16) -> String { format!("http://127.0.0.1:{}/", Port) }
