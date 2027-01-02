//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry: registered services keyed by name plus the discovery schedule
//!
//! ## Contract
//!
//! - `Struct::new(DiscoveryInterval) -> Self`: empty map, `LastDiscovery` set
//!   to now.
//! - `With_Clock(DiscoveryInterval, Clock) -> Self`: the same registry over an
//!   injected `Hosted::Time::Clock::Clock`; discovery stamps are its monotonic uptime
//!   readings.
//! - `Register(Service)`: inserts by `Service.Name` (replacing an existing
//!   entry) and stamps `LastDiscovery`.
//! - `Unregister(Name) -> Option<ServiceInfo::ServiceInfoServiceInfo>`: removes
//!   the entry, stamps `LastDiscovery` only when a service was removed, and
//!   returns it.
//! - `Get(Name)` / `GetMut(Name)`: look up by name, `None` when absent.
//! - `ShouldDiscover() -> bool`: `true` once the injected clock's uptime since
//!   `LastDiscovery` reaches `DiscoveryInterval`.
//! - `HealthyServices()` / `UnhealthyServices()`: partition values by
//!   `ServiceInfo::ServiceInfoServiceInfo::IsHealthy`.
//! - `MarkDiscovery()`: resets `LastDiscovery` to now.
//! - `Default`: builds with a 60 s discovery interval.
//!
//! ## Limits
//!
//! - `GetMut` does not stamp `LastDiscovery`.
//! - `HealthyServices` and `UnhealthyServices` return references in arbitrary
//!   map iteration order.
//! - Unknown names return `None`; there is no error type.

pub mod New;

pub mod Register;

pub mod Unregister;

pub mod Get;

pub mod GetMut;

pub mod ShouldDiscover;

pub mod HealthyServices;

pub mod UnhealthyServices;

pub mod MarkDiscovery;

pub mod ImplDefault;

#[cfg(test)]
mod Test;

/// Registered services keyed by name plus the discovery schedule.
#[derive(Clone)]
pub struct ServiceInfoServiceRegistryRow {
	/// Services keyed by `ServiceInfo::ServiceInfoServiceInfo::Name`.
	pub Services: BBTreeMap<String, ServiceInfo::ServiceInfoServiceInfo>,

	/// Monotonic uptime of the last registration, removal or explicit mark.
	pub LastDiscovery: Duration,

	/// Minimum time between discovery passes.
	pub DiscoveryInterval: Duration,

	/// Injected monotonic clock for discovery stamps.
	Clock: Arc<dyn Hosted::Time::Clock::Clock>,
}

impl std::fmt::Debug for ServiceInfoServiceRegistryRow {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("Services", &self.Services)
			.field("LastDiscovery", &self.LastDiscovery)
			.field("DiscoveryInterval", &self.DiscoveryInterval)
			.finish()
	}
}

use std::{sync::Arc, time::Duration};

use bbtree::unsync::BBTreeMap;

use crate::IPC::Common::ServiceInfo::ServiceInfo;
