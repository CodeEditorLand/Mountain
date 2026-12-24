//! # LibraryMountain::IPC::Common::ConnectionStatus: connection health tracking
//!
//! ## Contract
//!
//! - `ConnectionState::Enum`: `Connected`, `Connecting`, `Disconnected`, `Failed`,
//!   `Closing`, `Closed`.
//! - `Struct`: connection state snapshot with `state`, attempt count,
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


use crate::IPC::Common::ConnectionStatus::Struct as ConnectionStatus;


pub mod New;

pub mod UpdateState;

pub mod IsConnected;

pub mod IsHealthy;

pub mod CurrentStateDuration;

pub mod TimeSinceLastConnection;

pub mod ImplDefault;


/// Comprehensive connection status tracking
#[derive(Debug, Clone, Serialize)]
pub struct Struct {
	/// Current connection state
	pub state:ConnectionState::Enum,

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

pub mod ConnectionState;
