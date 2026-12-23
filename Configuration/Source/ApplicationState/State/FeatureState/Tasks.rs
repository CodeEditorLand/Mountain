//! # LibraryMountain::ApplicationState::State::FeatureState::Tasks: task execution and provider registry
//!
//! ## Contract
//!
//! - `TaskExecutionState`: holds `ActiveExecutions` (run-ID -> full execution
//!   state JSON with `state`, `pid`, `exitCode` and `taskId`), `TaskDefinitions`
//!   (run-ID -> fetched/resolved task DTO), `TaskProviders` (extHost provider
//!   handle -> `{ handle, type }`), `TaskSignatures` (canonical task signature
//!   -> run-ID, used to keep a custom-execution id stable) and the
//!   `NextExecutionID` counter behind `Arc`.
//! - `NextID() -> u64`: returns the current counter value and increments it.
//! - `Insert(<ID>, <Definition>) -> ()`: stores or replaces the definition for
//!   `<ID>`.
//! - `Get(<ID>) -> Option<Value>`: clone of the stored definition.
//! - `Remove(<ID>) -> ()`: drops the entry for `<ID>`.
//! - `Finish(<ID>, <ExitCode>) -> ()`: marks the execution `ended` with its
//!   exit code while keeping the state entry readable (the task id stays
//!   stable across start and end).
//! - `SetState(<ID>, <State>) -> ()`: updates the `state` field of an existing
//!   execution.
//! - `StoreTask(<ID>, <DTO>) -> ()` / `GetTask(<ID>) -> Option<Value>`: store
//!   and read a fetched or resolved task DTO by run-ID.
//! - `RegisterProvider(<Handle>, <Type>) -> ()` and
//!   `UnregisterProvider(<Handle>) -> ()`: store and remove an extHost task
//!   provider handle and its task type.
//! - `Providers() -> Vec<Value>`: registered providers as `{ handle, type }`.
//! - `HasProviders() -> bool`: whether any task provider is registered.
//! - `ProviderHandleForType(<Type>) -> Option<u32>`: handle of the provider
//!   registered for a task type.
//! - `RememberTaskSignature(<Signature>, <ID>) -> ()` and
//!   `TaskIDForSignature(<Signature>) -> Option<u64>`: remember and resolve the
//!   id minted by `$createTaskId` so a later fetch reuses it.
//! - `MUST` start `NextExecutionID` at 1 in `Default`.
//! - Refuses an unknown `<ID>`: `Get`, `GetTask` and `TaskIDForSignature`
//!   return `None` (mechanism: `Option`).
//!
//! ## Limits
//!
//! - The counter is `Relaxed`: ids are unique but carry no cross-thread
//!   ordering guarantee.
//! - `Insert` ignores the `Result` from `BBTreeMap::insert`, so a failed
//!   insertion is not reported.
//! - Does not inspect or validate the stored JSON.
//! - Ended executions and task definitions are retained for the process
//!   lifetime; no eviction policy is applied.
//! - Provider handles are the numeric handles the extHost sends; the registry
//!   does not verify that a handle is still alive on the extHost side.

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

use bbtree::BBTreeMap;
use serde_json::Value;

use crate::dev_log;

/// Registry of in-flight task executions.
#[derive(Clone)]
pub struct TaskExecutionState {
	/// Executions: run-ID → full execution state JSON.
	pub ActiveExecutions:Arc<BBTreeMap<u64, Value>>,

	/// Task definitions by run-ID (fetched or resolved DTOs).
	pub TaskDefinitions:Arc<BBTreeMap<u64, Value>>,

	/// Registered extHost task providers: handle → `{ handle, type }`.
	pub TaskProviders:Arc<BBTreeMap<u32, Value>>,

	/// Canonical task signature → run-ID minted by `$createTaskId`.
	pub TaskSignatures:Arc<BBTreeMap<String, u64>>,

	/// Monotonic counter used to stamp each new execution.
	pub NextExecutionID:Arc<AtomicU64>,
}

impl Default for TaskExecutionState {
	fn default() -> Self {
		dev_log!(
			"task",
			"[TaskExecutionState] Initializing default task execution state..."
		);

		Self {
			ActiveExecutions:Arc::new(BBTreeMap::new()),

			NextExecutionID:Arc::new(AtomicU64::new(1)),

			TaskDefinitions:Arc::new(BBTreeMap::new()),

			TaskProviders:Arc::new(BBTreeMap::new()),

			TaskSignatures:Arc::new(BBTreeMap::new()),
		}
	}
}

impl TaskExecutionState {
	/// Reserves the next unique run-ID (atomic fetch-add).
	pub fn NextID(&self) -> u64 {
		self.NextExecutionID.fetch_add(1, AtomicOrdering::Relaxed)
	}

	/// Inserts or replaces the stored definition for a run-ID.
	pub fn Insert(&self, id:u64, definition:Value) {
		let _ = self.ActiveExecutions.insert(id, definition);

		dev_log!("task", "[TaskExecutionState] Execution registered id={}", id);
	}

	/// Returns the stored definition for a run-ID, or `None` if not found.
	pub fn Get(&self, id:u64) -> Option<Value> {
		self.ActiveExecutions.read(&id, |_, Definition| Definition.clone())
	}

	/// Removes a run-ID from the registry (called on task.didEnd).
	pub fn Remove(&self, id:u64) {
		self.ActiveExecutions.remove(&id);

		dev_log!("task", "[TaskExecutionState] Execution removed id={}", id);
	}

	/// Marks an execution as ended while keeping its state readable.
	pub fn Finish(&self, id:u64, exit_code:Option<i64>) {
		let EndedAt = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|Duration| Duration.as_millis() as u64)
			.unwrap_or(0);

		let Changed = self
			.ActiveExecutions
			.update(&id, |_, Entry| {
				if !Entry.is_object() {
					*Entry = serde_json::json!({});
				}

				if let Some(Object) = Entry.as_object_mut() {
					Object.insert(
						"state".to_string(),
						serde_json::json!("ended"),
					);

					Object.insert(
						"endedAt".to_string(),
						serde_json::json!(EndedAt),
					);

					if let Some(Code) = exit_code {
						Object.insert(
							"exitCode".to_string(),
							serde_json::json!(Code),
						);
					}
				}
			})
			.is_some();

		if !Changed {
			let _ = self.ActiveExecutions.insert(
				id,
				serde_json::json!({
					"endedAt": EndedAt,
					"exitCode": exit_code,
					"id": id,
					"state": "ended",
				}),
			);
		}

		dev_log!(
			"task",
			"[TaskExecutionState] Execution finished id={} exitCode={:?}",
			id,
			exit_code
		);
	}

	/// Updates the `state` field of an existing execution.
	pub fn SetState(&self, id:u64, state:&str) {
		let _ = self.ActiveExecutions.update(&id, |_, Entry| {
			if let Some(Object) = Entry.as_object_mut() {
				Object.insert(
					"state".to_string(),
					serde_json::json!(state.to_string()),
				);
			}
		});
	}

	/// Stores a fetched or resolved task DTO under its run-ID.
	pub fn StoreTask(&self, id:u64, definition:Value) {
		let _ = self.TaskDefinitions.insert(id, definition);
	}

	/// Returns the stored task DTO for a run-ID.
	pub fn GetTask(&self, id:u64) -> Option<Value> {
		self.TaskDefinitions.read(&id, |_, Definition| Definition.clone())
	}

	/// Registers an extHost task provider handle and its task type.
	pub fn RegisterProvider(&self, handle:u32, task_type:&str) {
		let _ = self.TaskProviders.insert(
			handle,
			serde_json::json!({
				"handle": handle,
				"type": task_type,
			}),
		);

		dev_log!(
			"task",
			"[TaskExecutionState] Task provider registered handle={} type={}",
			handle,
			task_type
		);
	}

	/// Removes an extHost task provider handle.
	pub fn UnregisterProvider(&self, handle:u32) {
		self.TaskProviders.remove(&handle);

		dev_log!(
			"task",
			"[TaskExecutionState] Task provider unregistered handle={}",
			handle
		);
	}

	/// Returns every registered task provider as `{ handle, type }`.
	pub fn Providers(&self) -> Vec<Value> {
		self.TaskProviders.range_cloned::<u32, _>(..).map(|(_, Provider)| Provider).collect()
	}

	/// Returns whether at least one task provider is registered.
	pub fn HasProviders(&self) -> bool {
		self.TaskProviders.range_cloned::<u32, _>(..).next().is_some()
	}

	/// Returns the handle registered for `task_type`, if any.
	pub fn ProviderHandleForType(&self, task_type:&str) -> Option<u32> {
		self.TaskProviders
			.range_cloned::<u32, _>(..)
			.find_map(|(_, Provider)| {
				let Type = Provider.get("type").and_then(Value::as_str);

				if Type == Some(task_type) {
					Provider.get("handle").and_then(Value::as_u64).map(|Handle| Handle as u32)
				} else {
					None
				}
			})
	}

	/// Remembers the id minted for a canonical task signature.
	pub fn RememberTaskSignature(&self, signature:String, id:u64) {
		let _ = self.TaskSignatures.insert(signature, id);
	}

	/// Returns the id remembered for a canonical task signature.
	pub fn TaskIDForSignature(&self, signature:&str) -> Option<u64> {
		self.TaskSignatures.read(signature, |_, ID| *ID)
	}
}
