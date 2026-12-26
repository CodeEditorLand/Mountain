//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::Test: bounded proactor contract
//!
//! ## Contract
//!
//! - Overflow MUST evict the oldest job in the same sidecar lane, count it as
//!   dropped, record a bounded `Dropped` gap and keep the newest jobs.
//! - Per-sidecar order MUST be FIFO across interleaved submissions.
//! - A job for a disconnected sidecar MUST go to `Transport::enqueue_offline`
//!   (the existing offline queue adapter) and count `queued_offline` without
//!   calling `deliver`.
//! - A transient failure MUST be retried up to the policy bound, then either
//!   deliver (counting `retried`) or fail (counting `failed` and recording a
//!   `Failed` gap with attempts spent); the worker MUST continue with the next
//!   job.
//! - A permanent failure MUST stop after one attempt.
//! - The gap ring MUST retain only the newest `gap_capacity` entries and count
//!   evictions; the metrics snapshot MUST be owned.
//! - `submit` outside a Tokio runtime MUST return `Outcome::Degraded` without
//!   enqueueing or panicking; config capacities MUST be clamped.
//!
//! ## Limits
//!
//! - The production `VineTransport` is not exercised here: the suite uses the
//!   in-memory `Support::FakeTransport` and current-thread Tokio tests so
//!   worker scheduling is deterministic. The production adapter is verified by
//!   inspection only when a full Mountain build is not available.
//!
//! Because: the proactor's guarantees are about bounded retention, ordering,
//! retry classification and observable counters, all of which are decided in
//! the generic core independent of Vine.

mod Support;

#[path = "Test/Bounded_Queue_Drops_Oldest.rs"]
mod Bounded_Queue_Drops_Oldest;

#[path = "Test/Config_Clamps_Bounds.rs"]
mod Config_Clamps_Bounds;

#[path = "Test/Disconnected_Reuses_Offline_Queue.rs"]
mod Disconnected_Reuses_Offline_Queue;

#[path = "Test/Gap_Ring_Is_Bounded.rs"]
mod Gap_Ring_Is_Bounded;

#[path = "Test/Non_Retryable_Fails_Once_And_Worker_Continues.rs"]
mod Non_Retryable_Fails_Once_And_Worker_Continues;

#[path = "Test/Outside_Runtime_Degrades.rs"]
mod Outside_Runtime_Degrades;

#[path = "Test/Per_Sidecar_Ordering.rs"]
mod Per_Sidecar_Ordering;

#[path = "Test/Retry_Exhaustion_Records_Failed_Gap.rs"]
mod Retry_Exhaustion_Records_Failed_Gap;

#[path = "Test/Retry_Then_Success.rs"]
mod Retry_Then_Success;
