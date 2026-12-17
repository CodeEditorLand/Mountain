//! # Mountain::RPC::Telemetry::ServiceMetrics: metric snapshot DTO
//!
//! ## What this is
//!
//! Per-service metric snapshot capturing a named metric with `count` and
//! `sum`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a serializable data struct.
use serde::{Deserialize, Serialize};

/// Service metric snapshot: captures a named metric with count and sum.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	pub name:String,

	pub count:u64,

	pub sum:f64,
}
