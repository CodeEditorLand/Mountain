//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor: bounded single-flight extension install/download proactor
//!
//! ## Contract
//!
//! - Opt-in slice: compiled only with the existing `ReactorExtensionState`
//!   Cargo feature (the `Reactor` crate is an unconditional dependency; the
//!   feature selects this slice) and activated at runtime only when
//!   `LAND_EXTENSION_INSTALL_PROACTOR` is `1`/`true`/`on`/`yes`. With the
//!   feature off or the variable unset the existing direct gallery download,
//!   `extensions:install`, `extensionGallery:download` and
//!   `extensions:reinstall` handlers run unchanged.
//! - One `Runtime` owns every in-flight extension install/download flight
//!   through `Reactor::Operation::Operations` and one completion-driven
//!   `InstallProactor` actor. `Submit(work)` admits or coalesces a flight and
//!   returns a `Ticket`; `Ticket::Wait` resolves the closed `Outcome`
//!   (`Delivered`, `Failed`, `Degraded`, `Gap`, `TimedOut`, `Cancelled`).
//! - Single-flight per logical `FlightKey` (`Kind` + normalized identifier +
//!   version + target platform + options fingerprint): a duplicate caller
//!   attaches to the active or queued flight instead of starting a second
//!   download/install; the per-flight waiter list is bounded (`max_waiters`).
//! - Bounded concurrency and queue: at most `max_in_flight` prepare/download
//!   operations and `commit_capacity` commits run at once, at most `max_queue`
//!   flights wait in a FIFO queue, and a submission beyond both is refused
//!   immediately with `InstallGap::Overloaded` (never silently dropped or grown
//!   without bound).
//! - Two-stage install: the cancellable, deadline-bound prepare stage resolves
//!   the VSIX (gallery download or local path), verifies its checksum and
//!   requested signature, and returns an `InstallPlan`; the actor then admits a
//!   non-cancellable, no-deadline commit stage that runs the blocking
//!   `VSIXInstaller` staging/swap and the post-install state updates
//!   (`ScannedExtensions`, scan-generation bump, Cocoon delta, installed event,
//!   envelope). A prepare completion is applied only when its generational
//!   `RequestKey` is still the current request of the flight and
//!   `cancel_requested` is false, so a cancelled or timed-out prepare can never
//!   commit and a late/stale completion can never be applied to a newer flight.
//! - Cancellation/timeout: `Cancel(key)` removes a queued flight or marks a
//!   preparing flight cancelling and asks `Operations` to settle it
//!   `Cancelled`; `Cancel_All`/`Shutdown` do the same for every cancellable
//!   flight. A commit already running reports
//!   `CancelOutcome::Commit_In_Progress` and is left to finish so a successful
//!   blocking install always reaches its post-install state update instead of
//!   being abandoned half-committed. The prepare stage has one total deadline
//!   (`Config::timeout`).
//! - Observation: `Snapshot()`/`Subscribe()` expose the latest `Arc<Snapshot>`
//!   (`active`, `queued`, pool counts, closed flag, last settlement),
//!   `Ledger()` returns the bounded ring of settlements and stale drops,
//!   `Metrics()` combines owner counters with the operation runtime's
//!   `MetricsSnapshot`, and `Completions()` broadcasts typed
//!   `CompletionEvent`s.
//!
//! ## Limits
//!
//! - Compiled only under `ReactorExtensionState`; default builds do not compile
//!   this module and keep the legacy handlers byte-for-byte.
//! - The production bridge (`Bridge`) and the install handler
//!   (`ExtensionInstall::Fn::Proactor_Work`) only build `Work` closures around
//!   the existing gallery download and install pipeline; the proactor never
//!   performs I/O inside its actor handlers.
//! - A download flight and an install flight for the same gallery identifier
//!   are separate keys (`Kind` is part of `FlightKey`); duplicates within each
//!   kind coalesce, but an install does not reuse an in-flight standalone
//!   download.
//! - The prepare deadline covers only the prepare/download stage; a commit that
//!   has started is bounded by the blocking installer, not by a timer.
//! - Process-local only: flights do not survive a restart and are not visible
//!   to another Mountain process; the existing atomic cache/staging writes
//!   remain the cross-process safety net.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Bounds, deadlines and retry policy.
pub mod Config;

/// Typed completion events, bounded ledger entries and immutable snapshots.
pub mod Event;

/// Logical single-flight key and option fingerprint.
pub mod Key;

/// Owner and operation-runtime counters.
pub mod Metrics;

/// Closed stage, failure, gap and settlement vocabularies.
pub mod Outcome;

/// Cloneable runtime handle, tickets and typed cancellation commands.
pub mod Runtime;

/// Caller ticket awaiting one flight's settlement.
pub mod Ticket;

/// Production download work builder and shared execute entry point.
pub(crate) mod Bridge;

/// Re-export of the install handler's prepared plan type.
pub(crate) mod Plan;

/// Bounded attempt policy adapter.
pub(crate) mod Policy;

/// Dedicated shared Tokio runtime for the process-wide proactor.
pub(crate) mod Shared;

/// Coordinator state, admission helpers and the completion proactor actor.
pub(crate) mod State;

/// Injectable flight work and handler types.
pub(crate) mod Work;

#[cfg(test)]
mod Test;
