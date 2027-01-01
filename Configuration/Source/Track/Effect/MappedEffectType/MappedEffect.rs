//! # LibraryMountain::Track::Effect::MappedEffectType::MappedEffect: boxed effect type
//!
//! ## Contract
//!
//! - `MappedEffectTypeMappedEffect`: boxed `FnOnce(Arc<ApplicationRunTime>) -> Pin<Box<dyn
//!   Future<Output = Result<Value, String>> + Send>> + Send`.
//! - `MUST` keep every effect's output `Result<Value, String>` for IPC
//!   compatibility.
//!
//! ## Limits
//!
//! - Does not catch panics or convert errors; each body chooses its own
//!   `Result`.
//! - Does not clone `run_time`; the closure consumes the `Arc`.

/// A boxed, runnable effect: the type-erased unit of work that the dispatch
/// logic can execute.
pub type MappedEffectTypeMappedEffect = Box<
	dyn FnOnce(
			Arc<ApplicationRunTime>,
		)

			-> Pin<Box<dyn Future<Output = Result<Value, String>> + Send>>
		+ Send,

>;

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::Value;

use crate::RunTime::ApplicationRunTime::RunTimeApplicationRunTime as ApplicationRunTime;
