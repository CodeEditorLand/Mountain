//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Tasks: task execution and provider registry
//!
//! ## Contract
//!
//! - `RuntimeTasksRow`: holds `ActiveExecutions` (run-ID -> full execution
//!   state JSON with `state`, `pid`, `exitCode` and `taskId`),
//!   `TaskDefinitions` (run-ID -> fetched/resolved task DTO), `TaskProviders`
//!   (extHost provider handle -> `{ handle, type }`), `TaskSignatures`
//!   (canonical task signature -> run-ID, used to keep a custom-execution id
//!   stable) and the `NextExecutionID` counter behind `Arc`.
//! - Two storage modes share the same public read surface:
//!   - Default (`not(feature = "ReactorTasks")`): the four maps are shared
//!     `Arc<BBTreeMap<...>>` cells mutated in place and the counter is an
//!     `Arc<AtomicU64>`; every writer is synchronous.
//!   - `ReactorTasks`: one typed `Reactor::TasksReactor::TasksReactor` solely
//!     owns the four maps and the counter. Every write builds fresh copies of
//!     only the maps it changes, publishes a new immutable
//!     `Arc<Reactor::TasksSnapshot::TasksSnapshot>` through `Reactor::Latest`
//!     and only then replies. Read getters borrow the latest snapshot with no
//!     mutex; mutators are typed commands sent to the owning actor and awaited
//!     by the caller.
//! - `Default` never spawns a task: in reactor mode the handle starts with an
//!   empty snapshot and lazily starts its actor on the first async write, so
//!   `Tasks::RuntimeTasksRow::default()` is valid outside a Tokio runtime.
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
//! ## Reactor-mode signature changes
//!
//! - Under `ReactorTasks` the writers `NextID`, `Insert`, `Remove`, `Finish`,
//!   `SetState`, `StoreTask`, `RegisterProvider`, `UnregisterProvider`,
//!   `RememberTaskSignature`, `PruneEndedExecutions` and `PruneTaskDefinitions`
//!   are `async fn`: each sends a typed command to the owning actor and awaits
//!   its reply. Their default-mode signatures and bodies are unchanged.
//! - All read getters (`Get`, `GetTask`, `Providers`, `HasProviders`,
//!   `ProviderHandleForType`, `TaskIDForSignature`) stay synchronous in both
//!   modes.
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
//! - Reactor mode copies each mutated map before publishing, so write cost
//!   grows with the number of retained entries (bounded by the retention limits
//!   for executions, definitions and signatures).
//! - Reactor mode `NextID` returns `0` only when the actor is no longer
//!   accepting commands (for example during shutdown); the failure is logged.

/// Registry of in-flight task executions.
#[cfg(not(feature = "ReactorTasks"))]
#[derive(Clone)]
pub struct RuntimeTasksRow {
	/// Executions: run-ID → full execution state JSON.
	pub ActiveExecutions: Arc<BBTreeMap<u64, Value>>,

	/// Task definitions by run-ID (fetched or resolved DTOs).
	pub TaskDefinitions: Arc<BBTreeMap<u64, Value>>,

	/// Registered extHost task providers: handle → `{ handle, type }`.
	///
	/// The key is widened to `u64` because a shared `bbtree::BBTreeMap`
	/// needs inline keys, which `Auto` gives to 64- and 128-bit integers
	/// but not to `u32`.
	pub TaskProviders: Arc<BBTreeMap<u64, Value>>,

	/// Canonical task signature → run-ID minted by `$createTaskId`.
	pub TaskSignatures: Arc<BBTreeMap<String, u64>>,

	/// Monotonic counter used to stamp each new execution.
	pub NextExecutionID: Arc<AtomicU64>,

	/// Typed provider-registration broker: one owner per task provider handle.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

/// Registry of in-flight task executions.
///
/// `ReactorTasks` mode: the execution, definition, provider and signature maps
/// and the run-ID counter are owned by `Reactor::TasksReactor::TasksReactor`
/// and reached through this handle, whose synchronous getters borrow the
/// latest immutable snapshot and whose writers are async typed commands.
#[cfg(feature = "ReactorTasks")]
#[derive(Clone)]
pub struct RuntimeTasksRow {
	/// Handle to the task registry reactor; reads borrow the latest immutable
	/// snapshot and writes are typed commands.
	pub Reactor: Reactor::TasksHandle::TasksHandle,

	/// Typed provider-registration broker: one owner per task provider handle.
	pub Registrations:
		Common::Generated::ProviderRegistration::Provider_Registration,
}

pub mod MaxRetainedExecutions;

pub mod MaxRetainedDefinitions;

pub mod MaxRetainedSignatures;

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

/// Per-aggregate typed task registry reactor (only compiled under
/// `ReactorTasks`).
#[cfg(feature = "ReactorTasks")]
pub mod Reactor;

#[cfg(all(test, not(feature = "ReactorTasks")))]
mod Test;

#[cfg(not(feature = "ReactorTasks"))]
use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering as AtomicOrdering},
};

#[cfg(not(feature = "ReactorTasks"))]
use bbtree::BBTreeMap;
#[cfg(not(feature = "ReactorTasks"))]
use serde_json::Value;

use crate::dev_log;
