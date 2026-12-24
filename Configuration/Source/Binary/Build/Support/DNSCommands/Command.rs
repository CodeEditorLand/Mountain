//! # LibraryMountain::Binary::Build::Support::DNSCommands::Command: DNS Tauri commands
//!
//! ## Contract
//!
//! - `MUST` declare the DNS command modules: `Allowlist`, `Status`, `Server`,
//!   `Zone`, `Health`, `Resolve` and `Test`.
//! - Commands keep their `#[tauri::command]` names for `invoke_handler!`
//!   registration.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command.

/// Tauri command returning the DNS forward allowlist.
pub mod Allowlist;

/// Tauri command returning the aggregated DNS health snapshot.
pub mod Status;

/// Tauri command returning basic DNS server information.
pub mod Server;

/// Tauri command returning the static zone snapshot.
pub mod Zone;

/// Tauri command returning a boolean DNS health check.
pub mod Health;

/// Tauri command resolving one domain against the diagnostic resolver.
pub mod Resolve;

/// Tauri command returning whether one domain resolves.
pub mod Test;
