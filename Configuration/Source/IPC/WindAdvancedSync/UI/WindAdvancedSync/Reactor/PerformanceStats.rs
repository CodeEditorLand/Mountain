//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats: performance-stats reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed `Tick` command that advances the performance
//!   counters and returns the serialized snapshot.
//! - `PerformanceStatsReactor::PerformanceStatsReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns `PerformanceStats` after start
//!   and publishes a new immutable snapshot before replying.
//! - `Handle::Handle`: cheaply cloneable handle. Reads borrow the latest
//!   immutable `Arc<PerformanceStats>` snapshot from `Reactor::Latest`; the
//!   tick is a typed command awaited on the owning actor.
//! - `Handle::Handle::new` builds the zeroed stats without spawning a task, so
//!   it is safe outside a Tokio runtime.
//!
//! ## Limits
//!
//! - At most one actor task per handle; dropping every handle closes the
//!   mailbox and ends the task.
//! - `Tick` is the only writer: `peak_message_rate` and the message totals stay
//!   at their initial values, matching the default monitor.

pub mod Command;

pub mod PerformanceStatsReactor;

pub mod Handle;
