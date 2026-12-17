//! # Mountain::RPC::Vine::VineConnectionInfo: gRPC connection DTO
//!
//! ## What this is
//!
//! Vine gRPC connection info DTO identifying a remote gRPC service by name
//! (`service_name`) and `endpoint`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.
use serde::{Deserialize, Serialize};

/// Vine gRPC connection info: identifies a remote gRPC service by name and
/// endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub service_name:String,

	pub endpoint:String,
}
