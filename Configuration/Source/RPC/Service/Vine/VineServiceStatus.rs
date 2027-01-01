//! # LibraryMountain::RPC::Service::Vine::VineServiceStatus: service health enum
//!
//! ## Contract
//!
//! - `VineVineServiceStatus`: serializable connection status with `Connected`, `Disconnected`
//!   and `Error` variants.
//!
//! ## Limits
//!
//! - Does not carry an error message or timestamp for the `Error` variant.
//! - Does not track transitions or perform health checks.

/// Vine gRPC service connection status.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum VineVineServiceStatus {

	/// The service is connected.
	Connected,

	/// The service is disconnected.
	Disconnected,

	/// The service reported an error.
	Error,
}

use serde::{Deserialize, Serialize};
