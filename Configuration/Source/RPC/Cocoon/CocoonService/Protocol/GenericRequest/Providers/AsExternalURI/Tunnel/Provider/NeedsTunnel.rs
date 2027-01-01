//! # Providers::AsExternalURI::Tunnel::NeedsTunnel: remote tunnel requirement check
//!
//! ## Contract
//!
//! - `Fn(&MountainEnvironment) -> bool`: true when a remote authority is set
//!   (`Environment::Workspace::RemoteAuthority::Authority`; the one reader of
//!   `VSCODE_REMOTE_NAME`), when the extension host registered a tunnel
//!   provider (`TunnelProviderActive`), or when a remote tunnel service is
//!   recorded under `Services.TunnelProvider` `remote`.
//!
//! ## Limits
//!
//! - Environment and registration facts only; it does not open or probe a
//!   tunnel or contact a remote authority.

/// Returns true when loopback addresses need a tunnel to be externally
/// reachable.
pub fn Fn(Environment: &MountainEnvironment) -> bool {
	if crate::Environment::Workspace::RemoteAuthority::Authority::Fn().is_some()
	{
		return true;
	}

	if super::TunnelProviderActive::Fn(Environment) {
		return true;
	}

	Environment
		.ApplicationState
		.Feature
		.MainThread
		.Services
		.TunnelProvider
		.Get("remote")
		.is_some()
}

use crate::Environment::MountainEnvironment::MountainEnvironment;
