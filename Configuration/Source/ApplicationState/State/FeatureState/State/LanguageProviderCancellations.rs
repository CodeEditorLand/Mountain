//! # LibraryMountain::ApplicationState::State::FeatureState::State::LanguageProviderCancellations: pending language-provider cancellations
//!
//! ## Contract
//!
//! - `Snapshot::Snapshot`: immutable map from the renderer-supplied request id
//!   to the watch sender a provider forward registered.
//! - `Command::Command`: typed writes accepted by the cancellations reactor.
//!   `Register` inserts or replaces a sender; `Take` removes a sender and
//!   returns it to the caller.
//! - `Reactor::LanguageProviderCancellationsReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns the map after start, publishes
//!   a new immutable snapshot after every write and then replies.
//! - `Handle::Handle`: cheaply cloneable handle exposing synchronous snapshot
//!   reads (`Read`, `Snapshot`, `Sender`, `Contains`, `Len`, `IsEmpty`) and
//!   asynchronous typed writes (`Register`, `Take`).
//! - `Default` never spawns a task: the handle starts with an empty snapshot
//!   and lazily starts its actor on the first async write, so
//!   `FeatureState::State::FeatureStateStateRow::default()` stays valid outside
//!   a Tokio runtime.
//!
//! ## Limits
//!
//! - In-memory only; entries exist while a provider forward is in flight.
//! - Only compiled with `ReactorProviders`; the default mode keeps the shared
//!   `Arc<BBTreeMap<String, watch::Sender<bool>>>` field.

pub mod Command;

pub mod Snapshot;

pub mod Handle;

pub mod Reactor;

#[cfg(test)]
mod Test;
