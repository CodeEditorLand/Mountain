//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Core::Reactor: reusable MainThread registry reactors
//!
//! ## Contract
//!
//! - `Command::Command`: typed writes accepted by one JSON registry actor
//!   (`Insert`, `Remove`, `Take`, `Update`, `UpdateEntry`, `Merge`, `Append`,
//!   `AppendField`, `SetField`, `Increment`, `Clear`). Every command carries a
//!   one-shot reply completed after the new snapshot has been published.
//! - `RegistryReactor::RegistryReactor`: `Reactor::Actor::Reactor` that solely
//!   owns one registry's map after start. Its initial map is the snapshot
//!   supplied at spawn time; it never reads or writes another aggregate.
//! - `Handle::Handle`: cheaply cloneable handle for one registry. Sync readers
//!   (`Get`, `Contains`, `Keys`, `Values`, `Len`, `IsEmpty`) borrow the latest
//!   immutable `Arc<Snapshot>` from `Reactor::Latest` with no mutex. Async
//!   writers keep the original registry method names (`Insert`, `Remove`,
//!   `Take`, `Update`, `UpdateEntry`, `Merge`, `Append`, `AppendField`,
//!   `SetField`, `Increment`, `Clear`) and await the actor reply. `*Detached`
//!   methods are the documented synchronous write bridge for sync boundaries:
//!   they enqueue the same typed command without waiting and return a neutral
//!   value.
//! - `IDCounterCommand::Command`, `IDCounterReactor::IDCounterReactor` and
//!   `IDCounterHandle::Handle`: the same mechanism for one monotonic `u64`
//!   counter. `Peek` reads the latest snapshot synchronously; `Next` is the
//!   async typed write returning the minted value.
//! - Construction (`Handle::new`, `Handle::default`, `IDCounterHandle::new`,
//!   `IDCounterHandle::default`) never requires a Tokio runtime: outside one it
//!   spawns nothing and the actor starts lazily on the first async write.
//!   Inside a Tokio runtime it starts the actor eagerly so synchronous
//!   `*Detached` writes enqueue in call order.
//!
//! ## Limits
//!
//! - Each registry handle owns at most one actor task; dropping every clone
//!   closes the mailbox and ends that task.
//! - Snapshots are immutable maps of `Arc<Value>` entries: a write publishes a
//!   new map that shares every untouched entry with the previous snapshot.
//! - `*Detached` writes are fire-and-forget: they cannot report the replaced
//!   value, `bool`/`u64` results or read-your-writes. Converted async callers
//!   await the original-named async writers; only sync boundaries that ignore
//!   write results use the detached bridge.
//! - The default build does not compile the reactor modules at all; the tests
//!   under `Test` still run against the default mutex registry and atomics.

#[cfg(feature = "ReactorMainThread")]
pub mod Command;

#[cfg(feature = "ReactorMainThread")]
pub mod Handle;

#[cfg(feature = "ReactorMainThread")]
pub mod IDCounterCommand;

#[cfg(feature = "ReactorMainThread")]
pub mod IDCounterHandle;

#[cfg(feature = "ReactorMainThread")]
pub mod IDCounterReactor;

#[cfg(feature = "ReactorMainThread")]
pub mod RegistryReactor;

#[cfg(feature = "ReactorMainThread")]
pub mod Snapshot;

#[cfg(test)]
mod Test;
