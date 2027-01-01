//! # LibraryMountain::Binary::Build::Builder::Scheme::Registry::GetLandPort: look up a service port
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<u16>`: returns the port for a registered service, or
//!   `None` when the registry is uninitialized or the name is unknown.
//!
//! ## Limits
//!
//! - Reads only the HTTP port field.

/// Get the port for a registered service
///
/// # Parameters
///
/// - `name`: Domain name to look up
///
/// # Returns
///
/// - `Some(port)` if service is registered
/// - `None` if service not found
pub fn Fn(name:&str) -> Option<u16> {

	GetServiceRegistry::Fn()?.lookup(name).map(|s| s.port)
}

use super::GetServiceRegistry;
