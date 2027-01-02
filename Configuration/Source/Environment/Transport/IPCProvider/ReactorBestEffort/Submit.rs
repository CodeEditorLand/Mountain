//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Submit: fire-and-forget entry point
//!
//! ## Contract
//!
//! - `Fn(sidecar, method, parameters) -> Outcome<()>` MUST build a `Job` and
//!   submit it to `Global::Shared()`, returning that submission's `Outcome`
//!   immediately without awaiting delivery.
//! - It MUST NOT panic outside a Tokio runtime: the proactor returns
//!   `Outcome::Degraded` in that case.
//!
//! ## Limits
//!
//! - A thin entry point only; bounds, retry and gap recording live in the
//!   proactor.

/// Submit one fire-and-forget notification job to the shared proactor.
pub fn Fn(sidecar: String, method: String, parameters: Value) -> Outcome<()> {
	Global::Shared().submit(Job::new(sidecar, method, parameters))
}

use ::Hosted::Execution::BestEffort::Outcome::Outcome;
use serde_json::Value;

use super::{Global, Job};
