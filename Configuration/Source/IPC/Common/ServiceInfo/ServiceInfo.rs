//! # LibraryMountain::IPC::Common::ServiceInfo::ServiceInfo: service descriptor
//!
//! ## Contract
//!
//! - `Struct::new(Name, Version) -> Self`: starts `State` at `Starting`, zero
//!   uptime, empty dependencies, no endpoint and no heartbeat.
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

use std::time::{Duration, Instant};


use serde::Serialize;


use crate::IPC::Common::ServiceInfo::{
	ServiceEndpoint,
	ServicePerformance,
	ServiceState,
};


pub mod New;

pub mod UpdateState;

pub mod RecordHeartbeat;

pub mod IsHealthy;

pub mod AddDependency;


/// Live descriptor of one registered service.
#[derive(Debug, Clone, Serialize)]
pub struct Struct {
	/// Registered service name; also the registry key.
	pub Name:String,

	/// Service version string.
	pub Version:String,

	/// Current lifecycle state.
	pub State:ServiceState::Enum,

	/// Instant the current state was entered (not serialised).
	#[serde(skip)]
	pub StateSince:Instant,

	/// Last uptime reading refreshed by a heartbeat.
	pub Uptime:Duration,

	/// Most recent heartbeat instant, if one was recorded (not serialised).
	#[serde(skip)]
	pub LastHeartbeat:Option<Instant>,

	/// Names of services this service depends on.
	pub Dependencies:Vec<String>,

	/// Request/error counters and average response latency.
	pub Performance:ServicePerformance::Struct,

	/// Optional network endpoint.
	pub Endpoint:Option<ServiceEndpoint::Struct>,
}
