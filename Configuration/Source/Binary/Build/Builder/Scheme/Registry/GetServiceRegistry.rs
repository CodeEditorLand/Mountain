//! # LibraryMountain::Binary::Build::Builder::Scheme::Registry::GetServiceRegistry: read the registry
//!
//! ## Contract
//!
//! - `Fn() -> Option<ServiceRegistry>`: returns a clone of the global service
//!   registry, or `None` when it is unset or the lock is poisoned.
//!
//! ## Limits
//!
//! - Clones the registry handle; no error detail on a poisoned lock.

/// Returns a clone of the global service registry, or `None` when it is unset
/// or the lock is poisoned.
pub(crate) fn Fn() -> Option<ServiceRegistry> { Registry.read().ok()?.clone() }

use super::Registry::Static as Registry;

use crate::Binary::Build::Builder::ServiceRegistry::ServiceRegistry::ServiceRegistryServiceRegistry as ServiceRegistry;
