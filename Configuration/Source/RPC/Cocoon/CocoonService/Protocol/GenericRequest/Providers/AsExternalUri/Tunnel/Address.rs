//! # Providers::AsExternalUri::Tunnel::Address: tunnel address helpers
//!
//! ## Contract
//!
//! - Declares the three tunnel address children: `AddressOf`, `LocalAddressOf`
//!   and `WithAuthority`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.

/// Tunnel address reader.
pub mod AddressOf;

/// Tunnel local-address reader.
pub mod LocalAddressOf;

/// URI authority rewriter.
pub mod WithAuthority;
