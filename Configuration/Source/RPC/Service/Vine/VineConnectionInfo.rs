//! # LibraryMountain::RPC::Service::Vine::VineConnectionInfo: gRPC connection DTO
//!
//! ## Contract
//!
//! - `VineVineConnectionInfo`: serializable Vine gRPC connection info carrying
//!   `service_name` and `endpoint`.
//! - `MUST` round-trip through `serde` unchanged: every field is serialized.
//!
//! ## Limits
//!
//! - Does not validate the endpoint or resolve the service.
//! - Does not connect to the remote service.

/// Vine gRPC connection info: identifies a remote gRPC service by name and
/// endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VineVineConnectionInfo {
	/// Name of the remote gRPC service.
	pub service_name: String,

	/// Endpoint address of the remote gRPC service.
	pub endpoint: String,
}

use serde::{Deserialize, Serialize};
