//! # Mountain::RPC::Vine::VineServiceStatus: service health enum
//!
//! ## What this is
//!
//! Vine gRPC service connection status: `Connected`, `Disconnected` or
//! `Error`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain serializable enum.
use serde::{Deserialize, Serialize};

/// Vine gRPC service connection status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Enum {
	Connected,

	Disconnected,

	Error,
}
