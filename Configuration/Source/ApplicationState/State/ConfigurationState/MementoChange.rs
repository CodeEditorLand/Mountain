//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange: memento change notifications and metadata
//!
//! ## Contract
//!
//! - `Scope::MementoChangeScopeEnum`: the two memento scopes (`Global`,
//!   `WorkSpace`).
//! - `Target::Enum`: storage-target metadata (`Machine`, `User`) mirroring VS
//!   Code's `StorageTarget`.
//! - `Event::MementoChangeEventRow`: one scoped value-change notification
//!   carrying scope, key (`None` for clear-all), target metadata, external
//!   flag, old/new values and kind.
//! - `Registry::MementoChangeRegistryRow`: per-`ConfigurationState` table of
//!   value listeners, target listeners, storage-target metadata sidecars and
//!   persistence flush hooks. Listener callbacks run outside the registry
//!   locks.
//! - `Subscription::MementoChangeSubscription`: guard that unsubscribes a
//!   listener or flush hook when dropped (or when `Unsubscribe` is called).
//! - `FlushHook::MementoChangeFlushHook`: boxed async persistence hook awaited
//!   by `FlushMemento`.
//! - `TargetKey::Const`: VS Code's `TARGET_KEY` marker key. Writing it raw
//!   through the memento value writers resets the scope's target metadata from
//!   its JSON marker map, matching VS Code's `loadKeyTargets` behavior.
//!
//! ## Limits
//!
//! - The registry is process-local and is not persisted; target metadata is a
//!   sidecar so the `BBTreeMap<String, Value>` snapshot shape stays unchanged.
//! - Direct mutations of `MementoGlobalStorage`/`MementoWorkSpaceStorage` or
//!   `ReactorMemento::Handle` commands bypass the registry; only mutations
//!   through `ConfigurationState` memento APIs publish events and update target
//!   metadata.

pub mod Event;

pub mod FlushHook;

pub mod Kind;

pub mod Registry;

pub mod Scope;

pub mod Subscription;

pub mod Target;

pub mod TargetKey;

#[cfg(test)]
mod Test;
