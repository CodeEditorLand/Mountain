//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks: task execution and provider registry
//!
//! ## Contract
//!
//! - `Struct`: holds `ActiveExecutions` (run-ID -> full execution
//!   state JSON with `state`, `pid`, `exitCode` and `taskId`),
//!   `TaskDefinitions` (run-ID -> fetched/resolved task DTO), `TaskProviders`
//!   (extHost provider handle -> `{ handle, type }`), `TaskSignatures`
//!   (canonical task signature -> run-ID, used to keep a custom-execution id
//!   stable) and the `NextExecutionID` counter behind `Arc`.
//! - `NextID() -> u64`: returns the current counter value and increments it.
//! - `Insert(<ID>, <Definition>) -> ()`: stores or replaces the definition for
//!   `<ID>`.
//! - `Get(<ID>) -> Option<Value>`: clone of the stored definition.
//! - `Remove(<ID>) -> ()`: drops the entry for `<ID>`.
//! - `Finish(<ID>, <ExitCode>) -> ()`: marks the execution `ended` with its
//!   exit code while keeping the state entry readable (the task id stays stable
//!   across start and end).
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
//! - Bounded retention: `Finish` evicts the oldest ended executions beyond
//!   `MaxRetainedExecutions` (and their task definitions); `StoreTask` evicts
//!   the oldest non-active task definitions beyond `MaxRetainedDefinitions`;
//!   `RememberTaskSignature` evicts lexicographically first signatures beyond
//!   `MaxRetainedSignatures`. Active executions are never evicted.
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
//! - Eviction is approximate FIFO: execution/definition ids are monotonic, so
//!   oldest means smallest run id, and signature eviction is lexicographic (the
//!   map is keyed by signature, not insertion order).
//! - Provider handles are the numeric handles the extHost sends; the registry
//!   does not verify that a handle is still alive on the extHost side.

/// Registry of in-flight task executions.
#[derive(Clone)]
pub struct Struct {
	/// Executions: run-ID → full execution state JSON.
	pub ActiveExecutions:Arc<BBTreeMap<u64, Value>>,

	/// Task definitions by run-ID (fetched or resolved DTOs).
	pub TaskDefinitions:Arc<BBTreeMap<u64, Value>>,

	/// Registered extHost task providers: handle → `{ handle, type }`.
	///
	/// The key is widened to `u64` because a shared `bbtree::BBTreeMap`
	/// needs inline keys, which `Auto` gives to 64- and 128-bit integers
	/// but not to `u32`.
	pub TaskProviders:Arc<BBTreeMap<u64, Value>>,

	/// Canonical task signature → run-ID minted by `$createTaskId`.
	pub TaskSignatures:Arc<BBTreeMap<String, u64>>,

	/// Monotonic counter used to stamp each new execution.
	pub NextExecutionID:Arc<AtomicU64>,
}

mod MaxRetainedExecutions;
mod MaxRetainedDefinitions;
mod MaxRetainedSignatures;
pub mod ImplDefault;
pub mod NextID;
pub mod Insert;
pub mod Get;
pub mod Remove;
pub mod Finish;
pub mod PruneEndedExecutions;
pub mod SetState;
pub mod StoreTask;
pub mod PruneTaskDefinitions;
pub mod GetTask;
pub mod RegisterProvider;
pub mod UnregisterProvider;
pub mod Providers;
pub mod HasProviders;
pub mod ProviderHandleForType;
pub mod RememberTaskSignature;
pub mod TaskIDForSignature;

use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering as AtomicOrdering;
use bbtree::BBTreeMap;
use serde_json::Value;
use crate::dev_log;
