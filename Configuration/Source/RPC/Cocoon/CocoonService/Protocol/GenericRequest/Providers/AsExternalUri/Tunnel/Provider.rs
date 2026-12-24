//! # Providers::AsExternalUri::Tunnel::Provider: tunnel-provider state helpers
//!
//! ## Contract
//!
//! - Declares the four tunnel-provider children: `NeedsTunnel`, `RecordTunnel`,
//!   `TunnelProviderActive` and `TunnelProviderSideCar`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each helper.

/// Remote tunnel requirement check.
pub mod NeedsTunnel;

/// Tunnel descriptor recorder.
pub mod RecordTunnel;

/// Tunnel-provider activity check.
pub mod TunnelProviderActive;

/// Tunnel-provider sidecar lookup.
pub mod TunnelProviderSideCar;
