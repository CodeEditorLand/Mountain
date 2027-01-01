//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry::ServiceRegistry: local service registry type
//!
//! ## Contract
//!
//! - `ServiceRegistryServiceRegistry`: thread-safe `Arc<BBTreeMap<...>>` map of `LocalService::ServiceRegistryLocalService`
//!   with an optional certificate manager; methods live in the child leaves
//!   (`new`, `WithTLS`, `register`, `RegisterWithOptions`, `lookup`,
//!   `AllServices`, `HealthCheck`, `unregister`, `GetTLSConfig`, `UsesTLS`,
//!   `ImplDefault`).
//!
//! ## Limits
//!
//! - `HealthCheck` probes plain HTTP `127.0.0.1:<port>` only.
//! - `RegisterWithOptions` overwrites an existing name without error.

/// Create an empty HTTP-only registry.
pub mod new;

/// Create a registry with TLS support.
pub mod WithTLS;

/// Register a plain-HTTP service.
pub mod register;

/// Register a service with optional TLS settings.
pub mod RegisterWithOptions;

/// Look up a service by domain name.
pub mod lookup;

/// List all registered services.
pub mod AllServices;

/// Probe a registered service's HTTP health endpoint.
pub mod HealthCheck;

/// Remove a service from the registry.
pub mod unregister;

/// Build a TLS configuration for a service.
pub mod GetTLSConfig;

/// Report whether a service uses TLS.
pub mod UsesTLS;

/// Default registry (HTTP-only, empty).
pub mod ImplDefault;

/// Unit tests for the local service registry.
#[cfg(test)]
mod Test;

/// Registry for tracking local HTTP/HTTPS services.
///
/// Provides thread-safe methods to register and lookup services by domain name
/// through a concurrent `BBTreeMap`; an optional certificate manager supplies
/// TLS configuration on demand.
#[derive(Clone)]
pub struct ServiceRegistryServiceRegistry {

	/// Inner storage using a concurrent `BBTreeMap`
	services:Arc<BBTreeMap<String, LocalService>>,

	/// Optional certificate manager for HTTPS support
	cert_manager:Option<Arc<std::sync::Mutex<CertificateManager>>>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use super::LocalService::ServiceRegistryLocalService as LocalService;

use crate::Binary::Build::Support::CertificateManager::CertificateManager::CertificateManagerCertificateManager as CertificateManager;
