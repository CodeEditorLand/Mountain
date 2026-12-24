//! # Providers::AsExternalUri::Tunnel: tunnel-state helpers
//!
//! ## Contract
//!
//! - Declares the tunnel-state categories `Address` (`AddressOf`,
//!   `LocalAddressOf`, `WithAuthority`) and `Provider` (`NeedsTunnel`,
//!   `RecordTunnel`, `TunnelProviderActive`, `TunnelProviderSideCar`), plus
//!   `IsLoopback`, `TunnelForPort` and the private
//!   `TunnelForwardTimeoutMilliseconds`.
//! - Re-exports both categories so `Tunnel::<Name>` keeps naming every helper
//!   module directly.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own the tunnel
//!   helpers.

/// Tunnel address and authority helpers.
pub mod Address;

/// Tunnel-provider state helpers.
pub mod Provider;

/// Per-request timeout for opening a tunnel on demand.
pub(super) mod TunnelForwardTimeoutMilliseconds;

/// Loopback host-name predicate.
pub mod IsLoopback;

/// Existing tunnel lookup by port.
pub mod TunnelForPort;

pub use Address::*;

pub use Provider::*;
