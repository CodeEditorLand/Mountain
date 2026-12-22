//! # LibraryMountain::IPC::Common::ConnectionStatus: connection health tracking
//!
//! ## Contract
//!
//! - `ConnectionState`: `Connected`, `Connecting`, `Disconnected`, `Failed`,
//!   `Closing`, `Closed`.
//! - `ConnectionStatus`: connection state snapshot with `state`, attempt count,
//!   uptime, last error and `Instant` timestamps skipped by serde.
//! - `UpdateState(&mut Self, ConnectionState, Option<String>)`: on a state
//!   change, accumulates uptime when leaving `Connected`, stamps the matching
//!   timestamp, resets `state_since` and stores `last_error`.
//! - `IsConnected() -> bool`: `state == Connected`; `IsHealthy() -> bool`:
//!   `Connected` or `Connecting`.
//! - `CurrentStateDuration() -> Duration` and `TimeSinceLastConnection() ->
//!   Option<Duration>`: elapsed `Instant` reads.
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

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// The current state of an IPC connection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionState {

	/// Connection is active and healthy
	Connected,

	/// Connection is being established
	Connecting,

	/// Connection is temporarily unavailable
	Disconnected,

	/// Connection has failed and needs recovery
	Failed,

	/// Connection is being closed gracefully
	Closing,

	/// Connection is closed and will not reopen
	Closed,
}

/// Comprehensive connection status tracking
#[derive(Debug, Clone, Serialize)]
pub struct ConnectionStatus {

	/// Current connection state
	pub state:ConnectionState,

	/// When the connection entered its current state (skipped for
	/// serialization as Instant is not serializable)
	#[serde(skip)]
	pub state_since:Instant,

	/// Count of connection attempts
	pub connection_attempts:u32,

	/// Timestamp of last successful connection (skipped for serialization as
	/// Instant is not serializable)
	#[serde(skip)]
	pub last_connected:Option<Instant>,

	/// Timestamp of last disconnection (skipped for serialization as Instant
	/// is not serializable)
	#[serde(skip)]
	pub last_disconnected:Option<Instant>,

	/// Total uptime duration
	pub total_uptime:Duration,

	/// Reason for last disconnection (if any)
	pub last_error:Option<String>,
}

impl Default for ConnectionStatus {

	fn default() -> Self {
		Self {
			connection_attempts:0,

			last_connected:None,

			last_disconnected:None,

			last_error:None,

			state:ConnectionState::Disconnected,

			state_since:Instant::now(),

			total_uptime:Duration::ZERO,
		}
	}
}

impl ConnectionStatus {

	/// Create a default status: `Disconnected`, zero attempts, zero uptime.
	pub fn new() -> Self { Self::default() }

	/// Apply a state transition; ignored when `new_state` equals the current
	/// state. Leaving `Connected` adds the time since `last_connected` to
	/// `total_uptime`; entering `Connected` sets `last_connected` and
	/// increments `connection_attempts`; entering `Disconnected` or `Failed`
	/// sets `last_disconnected`; `last_error` is replaced on every accepted
	/// transition.
	pub fn UpdateState(
		&mut self,

		new_state:ConnectionState,

		error:Option<String>,
	) {
		if new_state != self.state {
			// Track downtime if disconnecting
			if self.state == ConnectionState::Connected {
				match self.last_connected {
					Some(connected_since) => {
						self.total_uptime += connected_since.elapsed();
					},

					None => {},
				}
			}

			// Update timestamps
			match new_state {
				ConnectionState::Connected => {
					self.last_connected = Some(Instant::now());

					self.connection_attempts += 1;
				},

				ConnectionState::Disconnected | ConnectionState::Failed => {
					self.last_disconnected = Some(Instant::now());
				},

				_ => {},
			}

			self.state = new_state;

			self.state_since = Instant::now();

			self.last_error = error;
		}
	}

	/// Check if connection is currently active
	pub fn IsConnected(&self) -> bool {
		self.state == ConnectionState::Connected
	}

	/// Check whether the state is `Connected` or `Connecting`.
	pub fn IsHealthy(&self) -> bool {
		matches!(
			self.state,

			ConnectionState::Connected | ConnectionState::Connecting
		)
	}

	/// Get the duration the connection has been in its current state
	pub fn CurrentStateDuration(&self) -> Duration {
		self.state_since.elapsed()
	}

	/// Duration since `last_connected`, or `None` if never connected.
	pub fn TimeSinceLastConnection(&self) -> Option<Duration> {
		self.last_connected.map(|t| t.elapsed())
	}
}
