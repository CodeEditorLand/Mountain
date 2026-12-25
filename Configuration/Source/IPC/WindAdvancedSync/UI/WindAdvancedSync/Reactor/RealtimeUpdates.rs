//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::RealtimeUpdates: real-time updates reactor
//!
//! ## Contract
//!
//! - `Command::Command`: typed commands `SubscribeToUpdates`, `QueueUpdate` and
//!   `TakePendingUpdates`.
//! - `RealtimeUpdatesReactor::RealtimeUpdatesReactor`: typed
//!   `Reactor::Actor::Reactor` that solely owns `RealTimeUpdateManager`
//!   (`Updates`, `Subscribers`, `UpdateQueue`, `LastBroadcast`) after start.
//! - `Handle::Handle`: cheaply cloneable handle. Subscriber lookups borrow the
//!   latest immutable `Arc<RealTimeUpdateManager>` snapshot from
//!   `Reactor::Latest`; subscription, enqueue and queue drain are typed
//!   commands awaited on the owning actor.
//! - `Handle::Handle::new` builds the empty manager without spawning a task, so
//!   it is safe outside a Tokio runtime.
//!
//! ## Limits
//!
//! - At most one actor task per handle; dropping every handle closes the
//!   mailbox and ends the task.
//! - `TakePendingUpdates` drains the queue in the actor and replies with the
//!   drained batch, so concurrent consumers never receive the same update
//!   twice.

pub mod Command;

pub mod RealtimeUpdatesReactor;

pub mod Handle;
