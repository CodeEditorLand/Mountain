//! # LibraryMountain::Binary::Build::Support::DNSCommands::DTO: DNS DTO structs
//!
//! ## Contract
//!
//! - `MUST` declare the DNS DTO modules: `DNSHealthStatus`,
//!   `DNSResolutionResult`, `DNSServerInfo`, `ForwardAllowList`, `StartupTime`,
//!   `ZoneInfo` and `ZoneRecord`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own each DTO.

/// DNS health snapshot DTO returned by `dns_get_health_status`.
pub mod DNSHealthStatus;

/// DNS resolution result DTO returned by `dns_resolve`.
pub mod DNSResolutionResult;

/// Basic DNS server information DTO returned by `dns_get_server_info`.
pub mod DNSServerInfo;

/// Forward allowlist DTO returned by `dns_get_forward_allowlist`.
pub mod ForwardAllowList;

/// Recorded DNS server bind instant.
pub mod StartupTime;

/// Authoritative-zone snapshot DTO returned by `dns_get_zone_info`.
pub mod ZoneInfo;

/// Single DNS zone record DTO.
pub mod ZoneRecord;
