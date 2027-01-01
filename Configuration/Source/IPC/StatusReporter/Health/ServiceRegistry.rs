//! # LibraryMountain::IPC::StatusReporter::Health::ServiceRegistry: service discovery registry
//!
//! ## Contract
//!
//! - Declares `HealthServiceRegistryRow`: the map of discovered services keyed
//!   by name plus the discovery schedule (`last_discovery`,
//!   `discovery_interval`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - `last_discovery` is milliseconds since the Unix epoch and
//!   `discovery_interval` is milliseconds, both owned by
//!   `Reporter::Discover::Service` and `Reporter::Start::Discovery`.

/// Known services and the schedule on which discovery refreshes them.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthServiceRegistryRow {
	/// Discovered services keyed by service name.
	pub services: BBTreeMap<String, ServiceInfo::HealthServiceInfoRow>,

	/// Unix epoch timestamp in milliseconds of the last discovery pass.
	pub last_discovery: u64,

	/// Milliseconds between discovery passes.
	pub discovery_interval: u64,
}

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

use crate::IPC::StatusReporter::Health::ServiceInfo;
