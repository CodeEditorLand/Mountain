//! # LibraryMountain::Binary::Build::Builder::Scheme::Registry: global service registry
//!
//! ## Contract
//!
//! - `Registry::Static`: process-wide `RwLock<Option<ServiceRegistry>>`.
//! - `InitServiceRegistry::Fn(<ServiceRegistry>)`: stores the global registry;
//!   logs and returns when the lock is poisoned.
//! - `GetServiceRegistry::Fn() -> Option<ServiceRegistry>`: clones the global
//!   registry, or `None` when unset or the lock is poisoned.
//! - `RegisterLandService::Fn(<Name>, <Port>)`: registers a `land://` domain
//!   with a `/health` path; logs and returns when the registry is
//!   uninitialised.
//! - `GetLandPort::Fn(<Name>) -> Option<u16>`: returns the registered port.
//!
//! ## Limits
//!
//! - Registration failures are not reported to the caller.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The global service registry cell.
#[path = "Registry/Registry.rs"]
pub mod Registry;

/// Initialize the global service registry.
#[path = "Registry/InitServiceRegistry.rs"]
pub mod InitServiceRegistry;

/// Clone the global service registry.
#[path = "Registry/GetServiceRegistry.rs"]
pub mod GetServiceRegistry;

/// Register a local service domain.
#[path = "Registry/RegisterLandService.rs"]
pub mod RegisterLandService;

/// Look up a registered service port.
#[path = "Registry/GetLandPort.rs"]
pub mod GetLandPort;
