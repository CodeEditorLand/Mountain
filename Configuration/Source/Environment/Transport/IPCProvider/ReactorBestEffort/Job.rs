//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Job: typed notification job
//!
//! ## Contract
//!
//! - `Job` MUST carry the destination `sidecar`, the notification `method` and
//!   its JSON `parameters` exactly as submitted.
//! - `Job::new` MUST accept any string-like sidecar and method and store them
//!   unchanged.
//!
//! ## Limits
//!
//! - A value type only; it holds no delivery state or attempt count.

use serde_json::Value;

/// One typed fire-and-forget notification job.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
	/// Destination sidecar identifier.
	pub sidecar: String,

	/// Notification method name.
	pub method: String,

	/// JSON parameters passed to the method.
	pub parameters: Value,
}

impl Job {
	/// Build a job from its destination, method and parameters.
	pub fn new(
		sidecar: impl Into<String>,

		method: impl Into<String>,

		parameters: Value,
	) -> Self {
		Self { sidecar: sidecar.into(), method: method.into(), parameters }
	}
}
