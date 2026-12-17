//! # Mountain::IPC::StatusReporter::ServiceInfo
//!
//! ## What this is
//!
//! Single-service descriptor produced by service discovery: identity, status,
//! heartbeat/uptime, dependency list, performance counters and optional gRPC
//! endpoint/port.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::{ServiceMetrics, ServiceStatus};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub name:String,

	pub version:String,

	pub status:ServiceStatus::Enum,

	pub last_heartbeat:u64,

	pub uptime:u64,

	pub dependencies:Vec<String>,

	pub metrics:ServiceMetrics::Struct,

	pub endpoint:Option<String>,

	pub port:Option<u16>,
}
