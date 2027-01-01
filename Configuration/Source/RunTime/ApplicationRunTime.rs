//! # LibraryMountain::RunTime::ApplicationRunTime: Echo-backed runtime
//!
//! ## Contract
//!
//! - `RunTimeApplicationRunTime`: Echo-scheduler-backed runtime holding a
//!   shared `Scheduler` and a shared `MountainEnvironment`.
//! - `Create::Fn(Scheduler, Environment) -> Struct`: constructs the runtime
//!   from both handles.
//! - `MUST` expose the same `MountainEnvironment` through
//!   `Has::EnvironmentHas`: the handle is shared, not copied (mechanism:
//!   `Arc::clone` in `GetEnvironment`).
//! - `ImplEnvironment`: `Environment::RuntimeEnvironment` is implemented as an
//!   empty marker impl.
//!
//! ## Limits
//!
//! - Construction is infallible: neither handle is validated.
//! - Does not execute or shut down anything itself: `Execute` and `Shutdown`
//!   own the method-per-file impls.

pub mod Create;

pub mod ImplEnvironment;

pub mod ImplHas;

#[derive(Clone)]
/// Echo-backed runtime that drives `Action::EffectActionRow` pipelines through
/// the work-stealing scheduler.
pub struct RunTimeApplicationRunTime {
	/// Shared handle to the application's central Echo scheduler.
	pub Scheduler: Arc<Scheduler>,

	/// Shared handle to the `MountainEnvironment` capability provider.
	pub Environment: Arc<MountainEnvironment>,
}

use std::sync::Arc;

use Echo::Scheduler::EchoScheduler as Scheduler;

use crate::Environment::MountainEnvironment::MountainEnvironment;
