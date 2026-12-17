//! # Mountain::IPC::StatusReporter::ServiceRegistry
//!
//! ## What this is
//!
//! Service-discovery registry: the map of known services plus the schedule on
//! which discovery refreshes it (`last_discovery`, `discovery_interval`).
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::IPC::StatusReporter::ServiceInfo;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub services:HashMap<String, ServiceInfo::Struct>,

	pub last_discovery:u64,

	pub discovery_interval:u64,
}
