//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::new: empty registry
//!
//! ## Contract
//!
//! - `new() -> Struct`: creates an empty HTTP-only registry with no certificate
//!   manager.
//!
//! ## Limits
//!
//! - Logs the creation; cannot fail.

impl Struct {

	/// Creates an empty HTTP-only registry.
	pub fn new() -> Self {
		dev_log!("lifecycle", "[ServiceRegistry] Creating new ServiceRegistry");

		Self { cert_manager:None, services:Arc::new(BBTreeMap::new()) }
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use super::Struct;

use crate::dev_log;
