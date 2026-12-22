//! # LibraryMountain::RunTime::ApplicationRunTime: Echo-backed runtime
//!
//! ## Contract
//!
//! - `ApplicationRunTime`: Echo-scheduler-backed runtime holding a shared
//!   `Scheduler` and a shared `MountainEnvironment`.
//! - `Create(Scheduler, Environment) -> Self`: constructs the runtime from both
//!   handles.
//! - `MUST` expose the same `MountainEnvironment` through `Has::Trait`: the
//!   handle is shared, not copied (mechanism: `Arc::clone` in
//!   `GetEnvironment`).
//! - `Environment::Trait` is implemented as an empty marker impl.
//!
//! ## Limits
//!
//! - Construction is infallible: neither handle is validated.
//! - Does not execute or shut down anything itself: `Execute` and `Shutdown`
//!   own the method-per-file impls.

use std::sync::Arc;

use Common::Environment::{self, Has};

use Echo::Scheduler::Struct as Scheduler;

use crate::{Environment::MountainEnvironment::MountainEnvironment, dev_log};

#[derive(Clone)]
/// Echo-backed runtime that drives `Action::Struct` pipelines through the
/// work-stealing scheduler.
pub struct ApplicationRunTime {

	/// Shared handle to the application's central Echo scheduler.
	pub Scheduler:Arc<Scheduler>,

	/// Shared handle to the `MountainEnvironment` capability provider.
	pub Environment:Arc<MountainEnvironment>,
}

impl ApplicationRunTime {

	/// Creates a new runtime instance with the given scheduler and environment.
	pub fn Create(
		Scheduler:Arc<Scheduler>,

		Environment:Arc<MountainEnvironment>,
	) -> Self {
		dev_log!("lifecycle", "new Echo-based instance created");

		Self { Environment, Scheduler }
	}
}

impl Has::Trait for ApplicationRunTime {

	/// Capability provider exposed by the runtime.
	type EnvironmentType = MountainEnvironment;

	/// Returns a shared clone of the runtime's environment handle.
	fn GetEnvironment(&self) -> Arc<Self::EnvironmentType> {
		self.Environment.clone()
	}
}

impl Environment::Trait for ApplicationRunTime {}
