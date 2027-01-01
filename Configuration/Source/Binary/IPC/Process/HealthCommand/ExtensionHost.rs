//! # LibraryMountain::Binary::IPC::Process::HealthCommand::ExtensionHost: extension host health probe
//!
//! ## Contract
//!
//! - `cocoon_extension_host_health() -> Result<bool, String>`: returns whether
//!   Vine's `cocoon-main` sidecar connection is live.
//! - Refuses fabricated readiness: a disconnected Cocoon returns `false`
//!   (mechanism: `IsClientConnected` result).
//! - `MUST` keep the snake_case wire name `cocoon_extension_host_health` to
//!   match Wind's `SharedProcessProxy` invoker.
//!
//! ## Limits
//!
//! - Does not probe the extension host beyond the sidecar connection state.

/// Reports whether the `cocoon-main` extension-host sidecar is connected.
///
/// # Errors
///
/// Does not currently return `Err`.
#[tauri::command]
pub async fn cocoon_extension_host_health() -> Result<bool, String> {

	Ok(Client::Connection::IsClientConnected::Fn("cocoon-main"))
}

use Vine::Client;
