//! # Providers::AsExternalURI::Tunnel::TunnelProviderActive: tunnel-provider activity check
//!
//! ## Contract
//!
//! - `Fn(&MountainEnvironment) -> bool`: true when `Services.TunnelProvider`
//!   holds the registered `provider` entry that
//!   `WorkspaceProvider::RegisterTunnelProvider` inserts (`{ handle, sidecar }`
//!   under `provider`). That registration is the one activity fact and matches
//!   upstream `ExtHostTunnelService.hasTunnelProvider()` (a registered tunnel
//!   provider is active); no separate `active` flag is written or read.
//!
//! ## Limits
//!
//! - Presence-based: an entry stays active until removed from the registry even
//!   if the extension host stopped answering `$forwardPort`.

/// Returns true when the extension host has an active tunnel provider.
pub fn Fn(Environment:&MountainEnvironment) -> bool {
	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TunnelProvider
 		.Get("provider")
 		.is_some()
}

use crate::Environment::MountainEnvironment::MountainEnvironment;
