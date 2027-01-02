//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceInfo: service descriptor
//!
//! ## Contract
//!
//! - `Struct::new(Name, Version) -> Self`: starts `State` at `Starting`, zero
//!   uptime, empty dependencies, no endpoint and no heartbeat.
//! - `With_Clock(Name, Version, Clock) -> Self`: the same descriptor over an
//!   injected `Hosted::Time::Clock::Clock`; `StateSince`, `LastHeartbeat` and `Uptime`
//!   are monotonic uptime readings from that clock.
//! - `UpdateState(NewState)`: stores `NewState` and resets `StateSince` to now.
//! - `RecordHeartbeat()`: stamps `LastHeartbeat` with now and, while `Running`,
//!   refreshes `Uptime` from `StateSince`.
//! - `IsHealthy() -> bool`: `true` only when `State.IsOperational()`, no
//!   recorded heartbeat is older than 30 s, and `Performance.ErrorRate()` is at
//!   most `0.1`.
//! - `AddDependency(Dependency)`: appends one dependency name.
//! - `MUST NOT` treat a missing `LastHeartbeat` as unhealthy; `None` skips the
//!   heartbeat check.
//!
//! ## Limits
//!
//! - `Uptime` advances only inside `RecordHeartbeat`; it is not a live clock.
//! - `StateSince` and `LastHeartbeat` are skipped by serde and are not part of
//!   the serialised descriptor.
//! - `IsHealthy` checks only state, heartbeat age and error rate; it does not
//!   probe the endpoint or dependencies.

pub mod New;

pub mod UpdateState;

pub mod RecordHeartbeat;

pub mod IsHealthy;

pub mod AddDependency;

#[cfg(test)]
mod Test;

/// Live descriptor of one registered service.
#[derive(Clone, Serialize)]
pub struct ServiceInfoServiceInfo {
	/// Registered service name; also the registry key.
	pub Name: String,

	/// Service version string.
	pub Version: String,

	/// Current lifecycle state.
	pub State: ServiceState::ServiceInfoServiceStateEnum,

	/// Monotonic uptime when the current state was entered (not serialised).
	#[serde(skip)]
	pub StateSince: Duration,

	/// Last uptime reading refreshed by a heartbeat.
	pub Uptime: Duration,

	/// Most recent heartbeat uptime, if one was recorded (not serialised).
	#[serde(skip)]
	pub LastHeartbeat: Option<Duration>,

	/// Names of services this service depends on.
	pub Dependencies: Vec<String>,

	/// Request/error counters and average response latency.
	pub Performance: ServicePerformance::ServiceInfoServicePerformance,

	/// Optional network endpoint.
	pub Endpoint: Option<ServiceEndpoint::ServiceInfoServiceEndpoint>,

	/// Injected monotonic clock for state, heartbeat and uptime readings.
	#[serde(skip)]
	Clock: Arc<dyn Hosted::Time::Clock::Clock>,
}

impl std::fmt::Debug for ServiceInfoServiceInfo {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("Name", &self.Name)
			.field("Version", &self.Version)
			.field("State", &self.State)
			.field("StateSince", &self.StateSince)
			.field("Uptime", &self.Uptime)
			.field("LastHeartbeat", &self.LastHeartbeat)
			.field("Dependencies", &self.Dependencies)
			.field("Performance", &self.Performance)
			.field("Endpoint", &self.Endpoint)
			.finish()
	}
}

use std::{sync::Arc, time::Duration};

use serde::Serialize;

use crate::IPC::Common::ServiceInfo::{
	ServiceEndpoint,
	ServicePerformance,
	ServiceState,
};
