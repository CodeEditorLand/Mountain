//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceRegistry: service registry
//!
//! ## Contract
//!
//! - `Struct::new(DiscoveryInterval) -> Self`: empty map, `LastDiscovery` set
//!   to now.
//! - `Register(Service)`: inserts by `Service.Name` (replacing an existing
//!   entry) and stamps `LastDiscovery`.
//! - `Unregister(Name) -> Option<ServiceInfo::Struct>`: removes the entry,
//!   stamps `LastDiscovery` only when a service was removed, and returns it.
//! - `Get(Name)` / `GetMut(Name)`: look up by name, `None` when absent.
//! - `ShouldDiscover() -> bool`: `true` once `LastDiscovery.elapsed()` reaches
//!   `DiscoveryInterval`.
//! - `HealthyServices()` / `UnhealthyServices()`: partition values by
//!   `ServiceInfo::Struct::IsHealthy`.
//! - `MarkDiscovery()`: resets `LastDiscovery` to now.
//! - `Default`: builds with a 60 s discovery interval.
//!
//! ## Limits
//!
//! - `GetMut` does not stamp `LastDiscovery`.
//! - `HealthyServices` and `UnhealthyServices` return references in arbitrary
//!   map iteration order.
//! - Unknown names return `None`; there is no error type.

use std::{
	collections::HashMap,
	time::{Duration, Instant},
};

use crate::IPC::Common::ServiceInfo::ServiceInfo;

/// Registered services keyed by name plus the discovery schedule.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Services keyed by `ServiceInfo::Struct::Name`.
	pub Services:HashMap<String, ServiceInfo::Struct>,

	/// Instant of the last registration, removal or explicit mark.
	pub LastDiscovery:Instant,

	/// Minimum time between discovery passes.
	pub DiscoveryInterval:Duration,
}

impl Struct {

	/// Build an empty registry with the given discovery interval.
	pub fn new(DiscoveryInterval:Duration) -> Self {
		Self {
			DiscoveryInterval,

			LastDiscovery:Instant::now(),

			Services:HashMap::new(),
		}
	}

	/// Insert or replace a service by name and stamp `LastDiscovery`.
	pub fn Register(&mut self, Service:ServiceInfo::Struct) {
		self.Services.insert(Service.Name.clone(), Service);

		self.LastDiscovery = Instant::now();
	}

	/// Remove a service by name; stamps `LastDiscovery` only on removal.
	pub fn Unregister(&mut self, Name:&str) -> Option<ServiceInfo::Struct> {
		self.Services.remove(Name).map(|Service| {
			self.LastDiscovery = Instant::now();

			Service
		})
	}

	/// Borrow a service by name.
	pub fn Get(&self, Name:&str) -> Option<&ServiceInfo::Struct> {
		self.Services.get(Name)
	}

	/// Mutably borrow a service by name without stamping `LastDiscovery`.
	pub fn GetMut(&mut self, Name:&str) -> Option<&mut ServiceInfo::Struct> {
		self.Services.get_mut(Name)
	}

	/// Whether `DiscoveryInterval` has elapsed since `LastDiscovery`.
	pub fn ShouldDiscover(&self) -> bool {
		self.LastDiscovery.elapsed() >= self.DiscoveryInterval
	}

	/// All registered services whose `IsHealthy` returns `true`.
	pub fn HealthyServices(&self) -> Vec<&ServiceInfo::Struct> {
		self.Services.values().filter(|S| S.IsHealthy()).collect()
	}

	/// All registered services whose `IsHealthy` returns `false`.
	pub fn UnhealthyServices(&self) -> Vec<&ServiceInfo::Struct> {
		self.Services.values().filter(|S| !S.IsHealthy()).collect()
	}

	/// Reset `LastDiscovery` to now.
	pub fn MarkDiscovery(&mut self) { self.LastDiscovery = Instant::now(); }
}

impl Default for Struct {

	/// Build with a 60 s discovery interval.
	fn default() -> Self { Self::new(Duration::from_secs(60)) }
}
