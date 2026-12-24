//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::AllServices: list services
//!
//! ## Contract
//!
//! - `AllServices() -> Vec<LocalService::Struct>`: returns every registered
//!   service in key order.
//!
//! ## Limits
//!
//! - Clones each record.

use super::Struct;
use crate::Binary::Build::Builder::ServiceRegistry::LocalService::Struct as LocalService;

impl Struct {
	/// Get all registered services
	///
	/// # Returns
	///
	/// A vector of all registered LocalService instances
	pub fn AllServices(&self) -> Vec<LocalService> {
		self.services
			.range_cloned::<String, _>(..)
			.map(|(_, Service)| Service)
			.collect()
	}
}
