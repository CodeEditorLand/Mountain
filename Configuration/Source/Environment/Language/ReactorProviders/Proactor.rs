//! # LibraryMountain::Environment::Language::ReactorProviders::Proactor: bounded completion-driven provider operations
//!
//! ## Contract
//!
//! - `Runtime::New(Config)` spawns one `ProviderProactor` through
//!   `Reactor::Operation::spawn_operations` on the current Tokio runtime and
//!   returns a handle whose `Submit` admits one provider invocation with
//!   `try_submit_with` (never waiting for a permit).
//! - Admission is bounded by `Config::max_in_flight`; overload returns
//!   `Outcome::Gap(ProviderGap::Overloaded)` immediately, increments the
//!   runtime's `rejected` counter and never starts the invoker.
//! - Every admitted invocation runs under one total `Config::timeout`, the
//!   `Policy` attempt bound and cooperative cancellation.
//!   `Runtime::Cancel(key)` or dropping the `Pending`/`Invoke` future settles
//!   it as `Cancelled` and drops the provider future, so the existing
//!   `CancelOnDrop` guard signals the sidecar.
//! - Each settlement routes one `CompletionEvent` to the proactor's bounded
//!   mailbox; the sink updates the runtime counters, records one
//!   `Reactor::Routing::Observation` in the bounded ledger and broadcasts the
//!   event to `Completions()` receivers in settlement order.
//! - `Runtime::Invoke(invocation, invoker)` applies the declared fallback
//!   policy to missing-provider/ext-host and unsupported/unknown-invocation
//!   gaps: `Fallback::Unavailable` returns the structured `Outcome::Gap`, while
//!   `Fallback::Legacy` / `Fallback::Degraded` delegate the invocation to the
//!   caller-supplied existing provider path and count one fallback. Overload,
//!   closed-mailbox and invalid-request gaps always stay structured so the
//!   in-flight bound is never bypassed. An invocation failure is never
//!   converted into an empty `Ok` value.
//! - `Runtime::MissingProvider(kind)` records a missing-provider gap and
//!   returns `Err(Error_Common::Enum::IPCError)` when the configured fallback
//!   is `Unavailable`, otherwise `Ok(())` so the caller's existing lookup path
//!   keeps its original behaviour.
//! - `Runtime::Shared()` is the process-wide runtime built on `Shared::Get()`,
//!   one shared multi-thread Tokio runtime used by tests too.
//! - `Submit_Protocol` / `Invoke_Protocol` admit a non-`ProviderType`
//!   `ProtocolInvocation` into the same bounded `Operations`, validating the
//!   protocol key and exact method against `Providers::Catalog::protocols()`
//!   and applying the same timeout, cancellation, retry, fallback, ledger and
//!   completion-event routing. Only manifest-declared request methods are
//!   admitted: a catalogued notification is rejected as an `InvalidRequest` gap
//!   before the invoker runs and is never delegated through fallback.
//!   `CompletionEvent::protocol` carries the protocol key for those operations.
//!
//! ## Limits
//!
//! - `Submit` / `Invoke` / `Cancel` require a Tokio runtime context (like
//!   `Operations`); `Shared()` enters the shared runtime while building so it
//!   can be called from anywhere.
//! - The provider invoker is caller-supplied; this module never opens a live
//!   ext-host connection itself.
//! - Completion mailbox and ledger capacities are bounded; a lagging broadcast
//!   receiver observes `Lagged` rather than unbounded buffering.
//! - Cancellation is cooperative at await points.

pub mod Config;

pub mod Event;

pub mod Invocation;

pub mod Metrics;

pub mod Outcome;

pub mod Policy;

pub mod Runtime;

pub mod Shared;

pub(crate) mod State;
