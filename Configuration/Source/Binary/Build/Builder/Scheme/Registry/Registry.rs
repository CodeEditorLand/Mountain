//! # LibraryMountain::Binary::Build::Builder::Scheme::Registry::Registry: the global registry cell
//!
//! ## Contract
//!
//! - `Static`: process-wide `RwLock<Option<ServiceRegistry>>`, initialized in
//!   Tauri setup before requests.
//!
//! ## Limits
//!
//! - Process-wide single slot.

// Global service registry (initialized in Tauri setup before requests).
pub(super) static Static: RwLock<Option<ServiceRegistry>> = RwLock::new(None);

use std::sync::RwLock;

use crate::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::ServiceRegistryServiceRegistry as ServiceRegistry;
