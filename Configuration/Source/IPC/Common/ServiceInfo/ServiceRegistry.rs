//! # Mountain::IPC::Common::ServiceInfo::ServiceRegistry
//!
//! ## What this is
//!
//! Map of registered services keyed by name plus a discovery cadence:
//! `Register`/`Unregister` stamp `LastDiscovery` implicitly, `ShouldDiscover`
//! turns true once the interval elapses, and `HealthyServices`/
//! `UnhealthyServices` partition by `IsHealthy`; default interval 60 s.
//!
//! ## What it refuses
//!
//! - Nothing at this level: unknown names return `None`.

use std::{
	collections::HashMap,
	time::{Duration, Instant},
};

use crate::IPC::Common::ServiceInfo::ServiceInfo;

#[derive(Debug, Clone)]
pub struct Struct {
	pub Services:HashMap<String, ServiceInfo::Struct>,

	pub LastDiscovery:Instant,

	pub DiscoveryInterval:Duration,
}

impl Struct {
	pub fn new(DiscoveryInterval:Duration) -> Self {
		Self {
			DiscoveryInterval,

			LastDiscovery:Instant::now(),

			Services:HashMap::new(),
		}
	}

	pub fn Register(&mut self, Service:ServiceInfo::Struct) {
		self.Services.insert(Service.Name.clone(), Service);

		self.LastDiscovery = Instant::now();
	}

	pub fn Unregister(&mut self, Name:&str) -> Option<ServiceInfo::Struct> {
		self.Services.remove(Name).map(|Service| {
			self.LastDiscovery = Instant::now();

			Service
		})
	}

	pub fn Get(&self, Name:&str) -> Option<&ServiceInfo::Struct> {
		self.Services.get(Name)
	}

	pub fn GetMut(&mut self, Name:&str) -> Option<&mut ServiceInfo::Struct> {
		self.Services.get_mut(Name)
	}

	pub fn ShouldDiscover(&self) -> bool {
		self.LastDiscovery.elapsed() >= self.DiscoveryInterval
	}

	pub fn HealthyServices(&self) -> Vec<&ServiceInfo::Struct> {
		self.Services.values().filter(|S| S.IsHealthy()).collect()
	}

	pub fn UnhealthyServices(&self) -> Vec<&ServiceInfo::Struct> {
		self.Services.values().filter(|S| !S.IsHealthy()).collect()
	}

	pub fn MarkDiscovery(&mut self) { self.LastDiscovery = Instant::now(); }
}

impl Default for Struct {
	fn default() -> Self { Self::new(Duration::from_secs(60)) }
}
