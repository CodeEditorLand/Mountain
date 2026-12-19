//! # Mountain::IPC::Common::ConnectionStatus
//!
//! ## What this is
//!
//! IPC connection health tracking: `ConnectionState`
//! (`Connected`/`Connecting`/`Disconnected`/`Failed`/`Closing`/`Closed`) and
//! `ConnectionStatus` with `UpdateState` (accumulates uptime, counts attempts,
//! stamps timestamps), `IsConnected`, `IsHealthy`,
//! `CurrentStateDuration`, `TimeSinceLastConnection`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable state struct (`Instant` fields
//!   skipped).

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
	/// Create a new connection status
	pub fn new() -> Self { Self::default() }

	/// Update connection state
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

	/// Check if connection is in a healthy state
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

	/// Get the duration since last successful connection
	pub fn TimeSinceLastConnection(&self) -> Option<Duration> {
		self.last_connected.map(|t| t.elapsed())
	}
}
