//! # Providers::AsExternalURI::Tunnel::Provider: tunnel-provider state helpers
//!
//! ## Contract
//!
//! - Declares the four tunnel-provider children: `NeedsTunnel`, `RecordTunnel`,
//!   `TunnelProviderActive` and `TunnelProviderSideCar`.
//! - `TunnelProviderActive` reads activity from the registered `provider` entry
//!   that `WorkspaceProvider::RegisterTunnelProvider` writes under
//!   `Services.TunnelProvider`; `TunnelProviderSideCar` reads that entry's
//!   `sidecar`; `NeedsTunnel` combines `RemoteAuthority::Authority`, provider
//!   activity and a recorded `remote` tunnel service; `RecordTunnel` stores a
//!   tunnel descriptor keyed by `host:port` in `Services.Tunnels`.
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
