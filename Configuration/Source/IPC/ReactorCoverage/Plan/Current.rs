//! # LibraryMountain::IPC::ReactorCoverage::Plan::Current: process-wide coverage plan
//!
//! ## Contract
//!
//! - `Fn()` MUST initialize the plan on first call through `Plan::Build::Fn()`
//!   and return the same `&'static CoveragePlan` afterwards.
//!
//! ## Limits
//!
//! - Built once per process; never rebuilt when features or connections change.

static PLAN: OnceLock<CoveragePlan> = OnceLock::new();

/// Return the process-wide coverage plan, building it once.
pub fn Fn() -> &'static CoveragePlan { PLAN.get_or_init(super::Build::Fn) }

use std::sync::OnceLock;

use Reactor::Coverage::CoveragePlan::CoveragePlan;
