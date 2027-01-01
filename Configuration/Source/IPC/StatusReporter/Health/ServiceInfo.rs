//! # LibraryMountain::IPC::StatusReporter::Health::ServiceInfo: service descriptor
//!
//! ## Contract
//!
//! - Declares `HealthServiceInfoRow`: one discovered service's identity,
//!   status, heartbeat, uptime, dependency list, metrics and optional
//!   endpoint/port.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only data struct; no field is validated
//!   or clamped.
//! - Units belong to `Reporter::Discover::Service`: `last_heartbeat` is
//!   milliseconds since the Unix epoch, `uptime` is seconds since reporter
//!   start.

/// One discovered service and its last measured state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthServiceInfoRow {
	/// Service name, for example `EditorService`.
	pub name: String,

	/// Version string reported by discovery.
	pub version: String,

	/// Lifecycle state reported by discovery.
	pub status: ServiceStatus::HealthServiceStatus,

	/// Unix epoch timestamp in milliseconds of the last heartbeat.
	pub last_heartbeat: u64,

	/// Seconds the service has been up since reporter start.
	pub uptime: u64,

	/// Names of services this service depends on.
	pub dependencies: Vec<String>,

	/// Performance counters for this service.
	pub metrics: ServiceMetrics::HealthServiceMetrics,

	/// Optional endpoint address (`localhost:<port>` from discovery).
	pub endpoint: Option<String>,

	/// Optional port assigned by discovery.
	pub port: Option<u16>,
}

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::Health::{ServiceMetrics, ServiceStatus};
