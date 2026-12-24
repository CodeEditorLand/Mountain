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
