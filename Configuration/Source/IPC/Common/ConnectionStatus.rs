//! # LibraryMountain::IPC::Common::ConnectionStatus: connection health tracking
//!
//! ## Contract
//!
//! - `ConnectionState::ConnectionStatusConnectionState`: `Connected`,
//!   `Connecting`, `Disconnected`, `Failed`, `Closing`, `Closed`.
//! - `CommonConnectionStatus`: connection state snapshot with `state`, attempt
//!   count, uptime, last error and monotonic-uptime timestamps skipped by
//!   serde; the timestamps are uptime readings from the injected
//!   `Hosted::Time::Clock::Clock`.
//! - `UpdateState(&mut Self, ConnectionState, Option<String>)`: on a state
//!   change, accumulates uptime when leaving `Connected`, stamps the matching
//!   timestamp, resets `state_since` and stores `last_error`.
//! - `IsConnected() -> bool`: `state == Connected`; `IsHealthy() -> bool`:
//!   `Connected` or `Connecting`.
//! - `CurrentStateDuration() -> Duration` and `TimeSinceLastConnection() ->
//!   Option<Duration>`: elapsed uptime reads from the injected clock.
//! - Refuses a transition to the current state: `UpdateState` leaves the record
//!   untouched (mechanism: equality guard).
//!
//! ## Limits
//!
//! - `ConnectionStatus` implements `Serialize` only, and `state_since`,
//!   `last_connected` and `last_disconnected` are omitted from the serialized
//!   form.
//! - `connection_attempts` counts transitions into `Connected`, not failed
//!   attempts.

pub mod New;

pub mod UpdateState;

pub mod IsConnected;

pub mod IsHealthy;

pub mod CurrentStateDuration;

pub mod TimeSinceLastConnection;

pub mod ImplDefault;

#[cfg(test)]
mod Test;

/// Comprehensive connection status tracking
#[derive(Clone, Serialize)]
pub struct CommonConnectionStatus {
	/// Current connection state
	pub state: ConnectionState::ConnectionStatusConnectionState,

	/// Monotonic uptime when the connection entered its current state
	/// (skipped for serialization as it is a process-local reading)
	#[serde(skip)]
	pub state_since: Duration,

	/// Count of connection attempts
	pub connection_attempts: u32,

	/// Monotonic uptime of the last successful connection (skipped for
	/// serialization)
	#[serde(skip)]
	pub last_connected: Option<Duration>,

	/// Monotonic uptime of the last disconnection (skipped for serialization)
	#[serde(skip)]
	pub last_disconnected: Option<Duration>,

	/// Total uptime duration
	pub total_uptime: Duration,

	/// Reason for last disconnection (if any)
	pub last_error: Option<String>,

	/// Injected monotonic clock for state and connection timestamps.
	#[serde(skip)]
	Clock: Arc<dyn Hosted::Time::Clock::Clock>,
}

impl std::fmt::Debug for CommonConnectionStatus {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		Formatter
			.debug_struct("Struct")
			.field("state", &self.state)
			.field("state_since", &self.state_since)
			.field("connection_attempts", &self.connection_attempts)
			.field("last_connected", &self.last_connected)
			.field("last_disconnected", &self.last_disconnected)
			.field("total_uptime", &self.total_uptime)
			.field("last_error", &self.last_error)
			.finish()
	}
}

pub mod ConnectionState;

use std::{sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

use crate::IPC::Common::ConnectionStatus::CommonConnectionStatus as ConnectionStatus;
