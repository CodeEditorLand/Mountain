//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Work: injectable flight work
//!
//! ## Contract
//!
//! - `Work` is one logical flight's injectable execution plan: its `FlightKey`,
//!   a `Prepare` handler and an optional `Commit` handler.
//! - `Prepare(attempt)` returns a boxed future that resolves to `Reply::Value`
//!   for a download (the cached `file://` URI) or `Reply::Prepared(plan)` for
//!   an install that must continue to its commit stage. A prepare failure is
//!   a `Failure { stage: Stage::Preparing, .. }`.
//! - `Commit(plan)` returns a boxed future that resolves to
//!   `Reply::Value(envelope)` for an install, or a `Failure { stage:
//!   Stage::Committing, .. }`.
//! - `Work::Download` has no commit handler; `Work::Install` always has one.
//! - Handlers are `Fn` (not `FnOnce`) so the operation runtime's attempt loop
//!   can rebuild an attempt after a retryable prepare failure.
//!
//! ## Limits
//!
//! - The proactor never runs real I/O itself: the production bridge supplies
//!   handlers that call the existing gallery download and VSIX install
//!   pipeline, while tests supply deterministic gated handlers.
//! - A handler is shared by every attempt of one flight; it must not assume it
//!   runs on a particular task or thread.

/// A boxed, sendable future returned by a flight handler.
pub(crate) type Box_Future<T> =
	Pin<Box<dyn Future<Output = T> + Send + 'static>>;

/// Prepare/download attempt handler: attempt number (1-based) to a future.
pub(crate) type Prepare_Handler =
	Arc<dyn Fn(u32) -> Box_Future<Result<Reply, Failure>> + Send + Sync>;

/// Commit attempt handler: prepared install plan to a future.
pub(crate) type Commit_Handler = Arc<
	dyn Fn(InstallPlan) -> Box_Future<Result<Reply, Failure>> + Send + Sync,
>;

/// One flight's injectable execution plan.
#[derive(Clone)]
pub(crate) struct Work {
	/// Logical single-flight key of this flight.
	pub(crate) key: FlightKey,

	/// Prepare/download attempt handler.
	pub(crate) prepare: Prepare_Handler,

	/// Commit handler; `Some` only for install flights.
	pub(crate) commit: Option<Commit_Handler>,
}

impl Work {
	/// Build a download flight (no commit stage).
	pub(crate) fn Download(key: FlightKey, prepare: Prepare_Handler) -> Self {
		Self { key, prepare, commit: None }
	}

	/// Build an install flight with a prepare and a commit handler.
	pub(crate) fn Install(
		key: FlightKey,

		prepare: Prepare_Handler,

		commit: Commit_Handler,
	) -> Self {
		Self { key, prepare, commit: Some(commit) }
	}
}

/// Payload produced by a prepare or commit handler.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Reply {
	/// Terminal value: the cached URI (download) or installed envelope
	/// (commit).
	Value(Value),

	/// Prepared install that must continue through the commit stage.
	Prepared(InstallPlan),
}

use std::{future::Future, pin::Pin, sync::Arc};

use serde_json::Value;

use super::{Key::FlightKey, Outcome::Failure, Plan::InstallPlan};
