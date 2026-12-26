//! # LibraryMountain::IPC::ReactorObservation: native IPC outcome observations
//!
//! ## Contract
//!
//! - Opt-in behind `ReactorObservation`. Wrapper hooks call `Record::Invoke`
//!   after one native entry completes and `Record::Notification` for envelope
//!   deliveries; the returned `Result` and its error are never changed.
//! - `Record::Invoke(command, succeeded, error)` classifies `command` through
//!   `Classify::Fn` (`ReactorCoverage::Shape::IsNotification::Fn` when
//!   `ReactorCoverage` is enabled, otherwise a conservative mirror of the same
//!   documented event-name heuristic) and records one observation.
//! - `Record::Notification(command, succeeded)` records one observation that is
//!   explicitly a notification.
//! - `Record::Discard(command, reason)` records one explicit, intentional
//!   discard (for example a Shim swallow-rule telemetry drop) in a bounded
//!   `Reactor::Coverage::GapRing` (capacity 64) keyed by the clipped command
//!   with route `Decision::Native` and the static rule reason. It never records
//!   arguments or payloads and never changes the caller's acknowledgement.
//! - With `ReactorParity` enabled, observations go to
//!   `ReactorParity::Runtime::Observe(command, Decision::Native, notification,
//!   succeeded)`: the shared `Router` ledger (capacity 256) and
//!   `coverage:native` health. Fidelity comes from the parity catalog (`Exact`
//!   for a descriptor-backed `Native` candidate, `Unverified` for generated
//!   routes and unlisted commands). Failures are `ResultKind::Failed`.
//! - Without `ReactorParity`, observations go to a module-local
//!   `Reactor::Routing::Ledger` (capacity 256, `Route::Native`,
//!   `Fidelity::Unverified`, implementation id `native:ipc`); successes are
//!   `Delivered` and failures are `Failed`.
//! - Every failed invocation, in both modes, is also recorded in a bounded
//!   `Reactor::Coverage::GapRing` (capacity 64) keyed by command with route
//!   `Decision::Native` and static reason `NativeIpcFailed`, and appended to a
//!   bounded 64-entry `FailureRing` holding only command, static reason and
//!   error byte length (never raw error text).
//! - `Snapshot::Fn()` and `Diagnostics::Snapshot()` return a `Report` with
//!   cumulative `total`, `delivered`, `degraded`, `failed`, `gaps`, `evicted`,
//!   `notifications`, `discards`, `discard_evicted`, `failure_gaps`,
//!   `failure_evicted`, the retained `surfaces`, `discard_gaps` and `failures`.
//! - `Reset::Fn()` clears this module's notification counter, explicit-discard
//!   ring, failure ring and failure gap ring (and the local ledger when
//!   `ReactorParity` is off); with `ReactorParity` on it also resets
//!   `coverage:native` health. It never clears the shared `Runtime` ledger,
//!   which is owned by `ReactorParity`.
//!
//! ## Limits
//!
//! - In-process and non-durable; counters are cumulative since process start
//!   (or since `Reset::Fn()` for module-local state).
//! - With `ReactorParity` enabled, `total`, `delivered`, `degraded`, `failed`,
//!   `gaps`, `evicted` and `surfaces` come from the shared `Runtime` ledger,
//!   which also holds coverage fallback observations; they are not native-only.
//!   `notifications`, `discards`, `discard_evicted`, `discard_gaps`,
//!   `failure_gaps`, `failure_evicted` and `failures` are native-only.
//! - Raw error strings and arguments are never stored; only the error byte
//!   length is retained.
//! - Memory is bounded: 256 ledger surfaces, 64 distinct discard gap commands
//!   (command names clipped to 160 bytes), 64 distinct failure gap commands and
//!   64 recent failure records. No path allocates per call beyond the ledger's
//!   surface key on first sight, a clipped discard command name when longer
//!   than the limit, and a failure record on error.
//! - Notification classification is a name heuristic only; an unrecognized
//!   event name is treated as a request.
//! - Wrapper hooks observe the final outcome returned by the forwarding call.
//!   When `ReactorCoverage` is also enabled, a command served by the coverage
//!   fallback is still attributed to the native entry by the wrapper and is
//!   also recorded by the fallback under its own decision; the wrapper cannot
//!   distinguish the two from its position.

pub mod Classify;

pub mod Diagnostics;

pub mod Discard;

pub mod Failure;

pub mod FailureRing;

pub mod Record;

pub mod Report;

pub mod Reset;

pub mod Snapshot;

mod State;

#[cfg(test)]
mod Test;
