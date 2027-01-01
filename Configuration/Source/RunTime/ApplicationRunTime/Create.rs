//! # LibraryMountain::RunTime::ApplicationRunTime::Create: construct runtime
//!
//! ## Contract
//!
//! - `Create(Scheduler, Environment) -> Struct`: constructs the runtime from
//!   both handles.
//!
//! ## Limits
//!
//! - Infallible: neither handle is validated.

impl RunTimeApplicationRunTime {
	/// Creates a new runtime instance with the given scheduler and environment.
	pub fn Create(
		Scheduler: Arc<Scheduler>,

		Environment: Arc<MountainEnvironment>,
	) -> Self {
		dev_log!("lifecycle", "new Echo-based instance created");

		Self { Environment, Scheduler }
	}
}

use std::sync::Arc;

use Echo::Scheduler::EchoScheduler as Scheduler;

use super::RunTimeApplicationRunTime;
use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};
