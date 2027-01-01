//! # LibraryMountain::ApplicationState::State::FeatureState::State::ExternalURIOpenersReactor: legacy external URI opener mirror
//!
//! ## Contract
//!
//! - `Snapshot::Snapshot`: immutable scheme-keyed map of legacy external URI
//!   opener registrations (one opener per scheme; last registration wins).
//! - `Command::Command`: typed writes accepted by the opener mirror reactor.
//!   `Insert` upserts one scheme row, `Remove` removes one scheme row and
//!   returns it, `RemoveByOpenerID` removes every scheme row registered by one
//!   opener id and returns the removed schemes, and `Clear` removes every row
//!   and returns how many were removed.
//! - `Reactor::ExternalURIOpenersReactor`: typed `Reactor::Actor::Reactor` that
//!   solely owns the map after start, publishes a new immutable snapshot after
//!   every write and then replies.
//! - `Handle::Handle`: cheaply cloneable handle exposing a `BBTreeMap`-
//!   compatible synchronous read facade (`read`, `scan`, `contains_key`, `len`,
//!   `is_empty`, `Read`, `Snapshot`) over the latest immutable snapshot and
//!   asynchronous typed writes (`Insert`, `Remove`, `RemoveByOpenerID`,
//!   `Clear`).
//! - `Default` never spawns a task: the handle starts with an empty snapshot
//!   and lazily starts its actor on the first async write.
//!
//! ## Limits
//!
//! - In-memory only; entries survive until replaced, unregistered by opener id,
//!   or cleared on Cocoon reconnect.
//! - Only compiled with `ReactorMainThread`; the default mode keeps the shared
//!   `Arc<BBTreeMap<String,
//!   ExternalURIOpenerRegistration::StateExternalURIOpenerRegistration>>`
//!   field.

pub mod Command;

pub mod Snapshot;

pub mod Handle;

pub mod Reactor;

#[cfg(test)]
mod Test;
