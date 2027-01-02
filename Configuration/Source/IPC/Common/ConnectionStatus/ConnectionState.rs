//! # LibraryMountain::IPC::Common::ConnectionStatus::ConnectionState: the current state of an IPC connection

/// The current state of an IPC connection
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectionStatusConnectionState {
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

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::IPC::Common::ConnectionStatus::ConnectionState::ConnectionStatusConnectionState as ConnectionState;
