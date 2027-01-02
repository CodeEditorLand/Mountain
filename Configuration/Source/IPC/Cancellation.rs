//! # LibraryMountain::IPC::Cancellation: cooperative cancellation
//!
//! ## Contract
//!
//! - `Admit::Fn(&AppHandle, Option<&str>, &str) ->
//!   State::Admission::StateAdmission`: pre-dispatch gate; registers a
//!   correlated request and returns its token, scope and count.
//! - `IsCancelled::Fn(&Option<Hosted::Time::Scope::Scope>) -> bool`: reads the
//!   one `Hosted::Time::Scope::Scope` cancellation handle (typed reasons, deadlines
//!   and cleanup guards live in that owner, not in a private `AtomicBool`).
//! - `Scoped::Fn(<Scope>, <Future>) -> <Output>`: runs the future with the
//!   admitted request published to the `State::CurrentRequest::Const`
//!   task-local.
//! - `BindCurrent::Fn(State::Target::Enum)`: publishes the handler's internal
//!   id (`searchID`, git `OperationID`) so `Consume::Fn` can fire the family's
//!   cancel verb.
//! - `Consume::Fn(&AppHandle, &str, &str) -> bool`: removes the in-flight
//!   entry, cancels its scope handle and fires the bound cancel verb; returns
//!   whether an entry was in flight.
//! - `Settle::Fn(&State::Admission::StateAdmission)`: removes the entry and
//!   decrements the server's in-flight count; safe after `Consume::Fn`.
//! - `MUST NOT` abort a handler: cancellation lands at the next cooperative
//!   boundary (`Consume::Fn` only cancels the scope and calls the family verb).
//! - Refuses a correlation id already tombstoned by an earlier `Cancel` with
//!   `State::Admission::StateAdmission { Refused: true }` (mechanism: `match`
//!   on the cancel registry).
//! - `MUST` bound the in-flight table at `State::InflightLimit::Const`;
//!   overflow clears the table with a warning (mechanism: count check in
//!   `Admit::Fn`).
//!
//! ## Limits
//!
//! - A poisoned cancel registry or an unmanaged `TauriIPCServer` degrades to
//!   admitting without the cancel-before-start check.
//! - A `Cancel` whose channel differs from the in-flight entry's channel is
//!   ignored (`Consume::Fn` returns `false`); an empty channel on either side
//!   falls back to id-only matching.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Admit;

pub mod BindCurrent;

pub mod Consume;

pub mod IsCancelled;

pub mod Scoped;

pub mod Settle;

pub mod State;
