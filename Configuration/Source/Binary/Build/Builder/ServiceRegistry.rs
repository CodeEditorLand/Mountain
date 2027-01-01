//! # LibraryMountain::Binary::Build::Builder::ServiceRegistry: local service registry
//!
//! ## Contract
//!
//! - `LocalService::ServiceRegistryLocalService`: registered service record with name, HTTP port,
//!   optional TLS port, TLS flag and optional health-check path;
//!   `LocalService::GetPort::Fn()` returns the TLS port or `port + 1000` when
//!   TLS is enabled.
//! - `ServiceRegistry::ServiceRegistryServiceRegistry`: thread-safe `Arc<BBTreeMap<...>>` map with
//!   optional certificate manager; `ServiceRegistry::new::Fn`,
//!   `ServiceRegistry::RegisterWithOptions::Fn`, `ServiceRegistry::lookup::Fn`,
//!   `ServiceRegistry::AllServices::Fn`, `ServiceRegistry::HealthCheck::Fn`,
//!   `ServiceRegistry::unregister::Fn`, `ServiceRegistry::GetTLSConfig::Fn` and
//!   `ServiceRegistry::UsesTLS::Fn` expose registration, lookup, health and TLS
//!   queries.
//! - Refuses an unknown domain with `None` from `lookup`/`UsesTLS` and `Err`
//!   from `HealthCheck`; reports connection, read and write health failures as
//!   `Ok(false)` (mechanism: `Option`/`Result` and `match`).
//!
//! ## Limits
//!
//! - `HealthCheck` probes plain HTTP `127.0.0.1:<port>` only and treats any
//!   non-200 response or connection/IO failure as unhealthy.
//! - `RegisterWithOptions` overwrites an existing name without error and only
//!   logs when TLS is requested without a certificate manager.
//! - `GetTLSConfig` returns `None` on lock poison or certificate build failure.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// A local HTTP/HTTPS service registered with the `land://` scheme.
pub mod LocalService;

/// Registry for tracking local HTTP/HTTPS services.
pub mod ServiceRegistry;
