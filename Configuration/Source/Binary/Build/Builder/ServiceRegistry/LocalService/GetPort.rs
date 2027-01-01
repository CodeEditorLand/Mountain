//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::LocalService::GetPort: effective port
//!
//! ## Contract
//!
//! - `GetPort() -> u16`: returns the TLS port when `use_tls` is set (falling
//!   back to `port + 1000`), otherwise the HTTP port.
//!
//! ## Limits
//!
//! - Does not probe whether the port is listening.

impl ServiceRegistryLocalService {

	/// Returns the TLS port when `use_tls` is set, otherwise the HTTP port.
	///
	/// A missing TLS port falls back to `port + 1000`.
	pub fn GetPort(&self) -> u16 {
		if self.use_tls {
			self.tls_port.unwrap_or_else(|| self.port + 1000)
		} else {
			self.port
		}
	}
}

use super::ServiceRegistryLocalService;
