//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks::Reactor::TasksSnapshot: TasksSnapshot

use std::sync::Arc;

use bbtree::BBTreeMap;
use serde_json::Value;

/// Immutable snapshot of the task registry's read-visible state.
///
/// The task reactor publishes a new snapshot after every accepted write. The
/// maps in a published snapshot are never mutated again; a writer copies the
/// affected maps into fresh `BBTreeMap`s before publishing, so readers borrow
/// the latest `Arc<TasksSnapshot>` without taking a mutex.
#[derive(Clone, Default)]
pub struct TasksSnapshot {
	/// Executions: run-ID → full execution state JSON.
	pub ActiveExecutions: Arc<BBTreeMap<u64, Value>>,

	/// Task definitions by run-ID (fetched or resolved DTOs).
	pub TaskDefinitions: Arc<BBTreeMap<u64, Value>>,

	/// Registered extHost task providers: handle → `{ handle, type }`.
	pub TaskProviders: Arc<BBTreeMap<u64, Value>>,

	/// Canonical task signature → run-ID minted by `$createTaskId`.
	pub TaskSignatures: Arc<BBTreeMap<String, u64>>,
}
