//! # LibraryMountain::Track::Effect::CreateEffectForRequest::Task::Execution::TaskProblemResultsStorage: task problem results map storage
//!
//! ## Contract
//!
//! - `Static`: process-wide map of per-run task problem-matcher results (run id
//!   -> `{ state, matchers, problems, hasErrors, exitCode }`), created on first
//!   use.
//!
//! ## Limits
//!
//! - Storage only; `TaskProblemResults::Fn` initializes and returns it.

/// Per-run task problem-matcher results: run id -> result snapshot.
pub(in crate::Track::Effect::CreateEffectForRequest::Domains::Workspace::Task) static Static:OnceLock<Mutex<HashMap<u64, Value>>> = OnceLock::new();

use std::{
	collections::HashMap,
	sync::{Mutex, OnceLock},
};

use serde_json::Value;
