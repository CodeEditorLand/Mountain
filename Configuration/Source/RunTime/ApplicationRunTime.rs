//! # Mountain::RunTime::ApplicationRunTime
//!
//! ## What this is
//!
//! Echo-scheduler-powered runtime executing `Action::Struct` pipelines through
//! the work-stealing scheduler; holds `Scheduler` and `Environment` handles and
//! implements `Has::Trait` / `Environment::Trait`. Method-per-file impls live as
//! siblings under `RunTime/Execute/` and `RunTime/Shutdown/`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: construction is infallible.

use std::sync::Arc;

use CommonLibrary::Environment::{self, Has};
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

		Self { Scheduler, Environment }
	}
}

impl Has::Trait for ApplicationRunTime {
	type EnvironmentType = MountainEnvironment;

	fn GetEnvironment(&self) -> Arc<Self::EnvironmentType> {
		self.Environment.clone()
	}
}

impl Environment::Trait for ApplicationRunTime {}
