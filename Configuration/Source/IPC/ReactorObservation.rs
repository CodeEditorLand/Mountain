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
//! - One IPC call is recorded exactly once, with the route and fidelity that
//!   actually served it:
//!   - a command that matched a native dispatch arm (or reached the existing
//!     non-coverage `NodeDeferred`/unhandled fallback) has no coverage receipt,
//!     so the wrapper's `Record::Invoke` records it as `Decision::Native`;
//!   - a command the `ReactorCoverage` fallback actually handled is recorded
//!     once by `Record::Fallback` (or `Record::FallbackOpen` for a circuit-open
//!     gap) under its fallback decision, route and catalog fidelity. The
//!     fallback marks the per-invocation `Invocation::Token`; the dispatcher
//!     publishes one receipt on the caller's task and `Record::Invoke` consumes
//!     it and records nothing, so no native duplicate is added;
//!   - a fallback decision of `Unavailable` is recorded once as a structured
//!     gap (`Route::Unavailable`, `Fidelity::Incompatible`, `ResultKind::Gap`,
//!     implementation `""`), never as a failed native observation;
//!   - native-arm observations are never lost: only invocations the fallback
//!     actually handled publish a receipt.
//! - `Record::Notification(command, succeeded)` records one observation that is
//!   explicitly a notification.
//! - `Record::Discard(command, reason)` records one explicit, intentional
//!   discard (for example a Shim swallow-rule telemetry drop) in a bounded
//!   `Reactor::Coverage::GapRing` (capacity 64) keyed by the clipped command
//!   with route `Decision::Native` and the static rule reason. It never records
//!   arguments or payloads and never changes the caller's acknowledgement.
//! - With `ReactorParity` enabled, observations go to
//!   `ReactorParity::Runtime::Observe(command, decision, notification,
//!   succeeded)`: the shared `Router` ledger (capacity 256) and implementation
//!   health. Fidelity comes from the parity catalog (`Exact` for a
//!   descriptor-backed `Native` candidate, `Unverified` for generated routes
//!   and unlisted commands). Failures are `ResultKind::Failed`. Native
//!   observations use `Decision::Native`; fallback-handled observations use the
//!   decision that actually ran.
//! - Without `ReactorParity`, observations go to a module-local
//!   `Reactor::Routing::Ledger` (capacity 256) with the same route, static
//!   implementation id and outcome category mapping (`Route::Native`,
//!   `Fidelity::Unverified`, implementation `native:ipc` for native arms;
//!   `Route::from(decision)` and route-intrinsic fidelity for fallback routes).
//! - Every native failed invocation is also recorded in a bounded
//!   `Reactor::Coverage::GapRing` (capacity 64) keyed by command with route
//!   `Decision::Native` and static reason `NativeIpcFailed`, and appended to a
//!   bounded 64-entry `FailureRing` holding only command, static reason and
//!   error byte length (never raw error text). Fallback failures and gaps are
//!   not native failures and never write these native-only rings.
//! - `SpanAttributes` exposes the structured observation metadata — `route`,
//!   `fidelity`, `result`, static `implementation` id and `notification` — for
//!   OTEL parity. `Attributes::Snapshot()` / `Snapshot::Attributes()` /
//!   `Diagnostics::Attributes()` return a bounded `AttributesReport` (capacity
//!   256 commands, latest observation per command, sorted by command name) and
//!   `Record::SpanAttributes(command)` returns the latest attributes for one
//!   command. `SpanAttributes::Labels()` yields static OTEL-ready `(key,
//!   value)` pairs; no telemetry dependency is added and no arguments,
//!   payloads, error text or secrets are ever stored.
//! - `Record::SpanLabels(command)` returns `ipc.command` plus the latest
//!   retained observation's labels. `Record::SpanLabelsForOutcome(command,
//!   succeeded, observed_fallback)` returns the labels for the invocation
//!   currently finishing, before the wrapper's `Record::Invoke` runs: the
//!   attributes the coverage fallback recorded for that call (carried on its
//!   per-invocation `Invocation::Token` via `Invocation::Remember`) when it was
//!   fallback-handled, otherwise the native labels `Record::Invoke` is about to
//!   record from the same classification and parity catalog. The dispatcher
//!   attaches these labels to its OTLP IPC span, so each span carries the
//!   route, fidelity, result and implementation of its own single recorded
//!   observation without a second parity table.
//! - `Snapshot::Fn()` and `Diagnostics::Snapshot()` return a `Report` with
//!   cumulative `total`, `delivered`, `degraded`, `failed`, `gaps`, `evicted`,
//!   `notifications`, `discards`, `discard_evicted`, `failure_gaps`,
//!   `failure_evicted`, the retained `surfaces`, `discard_gaps` and `failures`.
//! - `Reset::Fn()` clears this module's notification counter, explicit-discard
//!   ring, failure ring, failure gap ring and attributes table (and the local
//!   ledger when `ReactorParity` is off); with `ReactorParity` on it also
//!   resets `coverage:native` health. It never clears the shared `Runtime`
//!   ledger, which is owned by `ReactorParity`.
//!
//! ## Limits
//!
//! - In-process and non-durable; counters are cumulative since process start
//!   (or since `Reset::Fn()` for module-local state).
//! - With `ReactorParity` enabled, `total`, `delivered`, `degraded`, `failed`,
//!   `gaps`, `evicted` and `surfaces` come from the shared `Runtime` ledger,
//!   which holds both native and coverage fallback observations; they are not
//!   native-only. Each invocation is recorded once, under the route that served
//!   it. `notifications`, `discards`, `discard_evicted`, `discard_gaps`,
//!   `failure_gaps`, `failure_evicted` and `failures` are native-only.
//! - Raw error strings and arguments are never stored; only the error byte
//!   length is retained.
//! - Memory is bounded: 256 ledger surfaces, 64 distinct discard gap commands
//!   (command names clipped to 160 bytes), 64 distinct failure gap commands, 64
//!   recent failure records, 256 attributed commands and 256 unconsumed
//!   coverage receipts. No path allocates per call beyond the ledger's surface
//!   key on first sight, a clipped discard command name when longer than the
//!   limit, a failure record on error, the attributes key on first sight and
//!   the per-invocation token/receipt while the fallback handoff is active.
//! - Notification classification is a name heuristic only; an unrecognized
//!   event name is treated as a request.
//! - Wrapper hooks observe the final outcome returned by the forwarding call.
//!   With `ReactorCoverage` also enabled, the dispatcher and fallback hand the
//!   wrapper a receipt for commands the fallback handled, so the wrapper skips
//!   its native record for those calls; the receipt is matched on the caller's
//!   Tokio task id and command. A caller that invokes the dispatcher without
//!   the wrapper's `Record::Invoke` leaves a receipt that cannot match another
//!   task and is evicted oldest-first at capacity.
//! - The attributes table keeps only the latest observation per command;
//!   displaced commands are counted in `evicted` and no longer resolvable by
//!   `Record::SpanAttributes`. `Record::SpanLabels` therefore describes the
//!   latest retained observation, which may belong to an earlier or concurrent
//!   call of the same command; the dispatcher's OTLP span uses
//!   `Record::SpanLabelsForOutcome` to describe the current call instead.
//!   `SpanLabelsForOutcome` projects native labels without recording; the
//!   wrapper's `Record::Invoke` remains the single native record.

pub mod Attributes;

pub mod Classify;

pub mod Diagnostics;

pub mod Discard;

pub mod Failure;

pub mod FailureRing;

pub mod Invocation;

pub mod Record;

pub mod Report;

pub mod Reset;

pub mod Snapshot;

pub mod SpanAttributes;

mod State;

#[cfg(test)]
mod Test;
