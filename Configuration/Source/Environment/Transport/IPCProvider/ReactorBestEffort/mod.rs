//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort: fire-and-forget sidecar notification proactor
//!
//! ## Contract
//!
//! - Opt-in behind the `ReactorBestEffort` feature. With the feature off this
//!   module is not compiled and the default `SendNotificationToSideCar` /
//!   `SendNotificationBatchToSideCar` path in `Contract::ImplIPCProvider` is
//!   unchanged: direct send when connected, existing offline queue when not,
//!   error result on a failed direct send.
//! - `Submit::Fn(sidecar, method, parameters) -> Outcome<()>` enqueues a typed
//!   `Job` into that sidecar's bounded FIFO lane and returns
//!   `Outcome::Queued(())` as soon as the job is accepted; it never awaits a
//!   sidecar. On overflow it evicts the oldest job in the same lane, increments
//!   `dropped`, records a `Dropped` gap, and still accepts the new job.
//! - `Config::per_sidecar_capacity` bounds each lane (default 256, clamped to
//!   `1..=4096`, optional env override `LAND_REACTOR_NOTIFY_CAPACITY`);
//!   `Config::gap_capacity` bounds the gap ring (default 64, clamped to
//!   `1..=1024`); `Config::policy` is a bounded
//!   `Hosted::Execution::BestEffort:: RetryPolicy` (default 2 attempts, fixed
//!   25 ms backoff).
//! - One worker task per non-empty sidecar lane is spawned lazily on the
//!   current Tokio runtime. The worker drains the lane in FIFO order: when
//!   `Vine::Client::Connection::IsClientConnected::Fn` is false it hands the
//!   job to the existing `Queue::Operations::Enqueue::Fn` offline queue (not a
//!   second queue) and counts `queued_offline`; when connected it delivers via
//!   `Vine::Client::Dispatch::SendNotification::Fn` under the bounded retry
//!   policy and counts `delivered` or, after exhaustion, `failed` plus a
//!   `Failed` gap. A failed job never kills the worker; the next queued job is
//!   processed.
//! - Only errors where nothing was sent are retried (`ClientNotConnected`,
//!   `ConnectionFailed`, `ConnectionLost`, `RequestTimeout`,
//!   `TonicTransportError`, `Delivery(NotAdmitted)` and `Delivery(NotSent)`);
//!   permanent and ambiguous outcomes (`RPCError`, `MessageTooLarge`,
//!   `SerializationError`, `Delivery(StreamClosed)`, `Delivery(Timeout)`) are
//!   not retried, so a notification is not duplicated by a retry.
//! - `Diagnostics::Snapshot() -> BestEffortMetrics` exposes `submitted`,
//!   `delivered`, `queued_offline`, `retried`, `dropped`, `failed`, `degraded`,
//!   `pending`, `gaps_evicted` and the oldest-first `last_gaps` retained by the
//!   bounded gap ring.
//! - Outside a Tokio runtime `submit` MUST NOT panic: it enqueues nothing,
//!   increments `degraded` and returns `Outcome::Degraded` with the fallback
//!   detail.
//! - `SendNotificationBatchToSideCar` under the feature submits every `(method,
//!   parameters)` entry in order as a separate job and returns `Ok(())` once
//!   the submissions are accepted; a batch stops at the first submission that
//!   is not accepted, leaves earlier entries queued and returns the refusal as
//!   `IPCError`; feature-off keeps the existing direct-send/offline-queue path.
//! - `SendNotificationToSideCar` under the feature returns `Ok(())` once
//!   `Submit::Fn` reports `Queued` (span outcome `accepted`), and maps a
//!   non-accepted outcome (`Degraded`, `Dropped`, `Skipped`, `Failed`) to
//!   `Err(IPCError)` with the outcome detail and span outcome `degraded`,
//!   `dropped`, `skipped` or `error`; the default feature-off path keeps
//!   `sent`/`queued`/`error`.
//!
//! ## Limits
//!
//! - In-process and non-durable: pending jobs are lost on shutdown, and the gap
//!   ring retains only the newest `gap_capacity` entries.
//! - Single-runtime assumption (same as other static Mountain proactors): the
//!   process-wide `Global::Shared` proactor is created once, and each worker is
//!   spawned on the Tokio runtime current at the submission that started it. Do
//!   not drive submissions from two runtimes and expect one worker pool.
//! - Per-sidecar lanes are independent: a slow or retrying sidecar delays only
//!   its own lane; ordering is FIFO per sidecar, not global across sidecars.
//! - The fixed retry backoff sleeps only the lane's worker; it is not jittered
//!   and there is no per-job deadline beyond the bounded attempt count.
//! - `BestEffortMetrics::last_gaps` is a snapshot copy, not a live view.
//!
//! Because: event propagation must not await a slow or absent sidecar, yet
//! overflow, disconnection and delivery failure must stay bounded, observable
//! and predictable instead of silently growing or retrying forever.

#[path = "BestEffortMetrics.rs"]
mod BestEffortMetrics_Impl;

pub use BestEffortMetrics_Impl::BestEffortMetrics;

#[path = "Config.rs"]
mod Config_Impl;

pub use Config_Impl::Configuration;

pub mod Diagnostics;

#[path = "Gap.rs"]
mod Gap_Impl;

pub use Gap_Impl::Gap;

#[path = "GapKind.rs"]
mod GapKind_Impl;

pub use GapKind_Impl::GapKind;

pub mod Global;

#[path = "Job.rs"]
mod Job_Impl;

pub use Job_Impl::Job;

mod Lane;

#[path = "Proactor.rs"]
mod Proactor_Impl;

pub use Proactor_Impl::Proactor;

mod State;

pub mod Submit;

#[path = "Transport.rs"]
mod Transport_Impl;

pub use Transport_Impl::Transport;

#[path = "VineTransport.rs"]
mod VineTransport_Impl;

pub use VineTransport_Impl::VineTransport;

mod WorkerGuard;

#[cfg(test)]
mod Test;
