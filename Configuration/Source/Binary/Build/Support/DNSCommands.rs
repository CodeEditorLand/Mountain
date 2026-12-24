//! # LibraryMountain::Binary::Build::Support::DNSCommands: Mist DNS commands
//!
//! ## Contract
//!
//! - `MUST` declare the DNS DTO category (`DTO`: `DNSHealthStatus`,
//!   `DNSResolutionResult`, `DNSServerInfo`, `ForwardAllowList`, `StartupTime`,
//!   `ZoneInfo`, `ZoneRecord`) and command category (`Command`: `Allowlist`,
//!   `Status`, `Server`, `Zone`, `Health`, `Resolve`, `Test`).
//! - Commands keep their `#[tauri::command]` names for `invoke_handler!`
//!   registration.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each command and
//!   DTO.
//! - `Tests` proves JSON round-trips for the DTO structs only.
//!
//! Schema index: this file declares its children and holds no production
//! definition of its own.

/// DNS DTO structs and the recorded startup instant.
pub mod DTO;

/// Tauri DNS command handlers.
pub mod Command;

/// JSON round-trip proofs for the DNS DTO structs.
#[cfg(test)]
mod Tests;
