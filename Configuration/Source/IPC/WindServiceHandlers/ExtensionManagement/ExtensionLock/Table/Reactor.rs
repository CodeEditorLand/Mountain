//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor: per-extension typed lock reactors (`ReactorExtensionLock`)
//!
//! ## Contract
//!
//! - `LockReactor::LockReactor`: typed `::Reactor::Actor::Reactor` that solely
//!   owns one extension id's `Held`, `HeldWindow` and FIFO `Waiters` state. It
//!   is the only mutator of that state; no mutex guards lock state.
//! - `Router::RouterReactor`: typed reactor that solely owns the extension-id
//!   to `ReactorHandle<Command>` map. `Lookup` creates an extension actor on
//!   first use and returns its handle; `Handles` snapshots the handles for a
//!   broadcast release; `ReleaseWindow` dispatches a window release to every
//!   extension actor.
//! - `Runtime`: process-wide lazy router handle and the synchronous enqueue
//!   path used by `Guard::Drop` and the synchronous window-close hook.
//!
//! ## Design choice
//!
//! Per-extension actors were chosen over one lock-manager actor for maximum
//! granularity: an acquire, release or window release on one extension never
//! queues behind a slow command for another extension. The router owns only
//! the actor registry and never inspects or mutates lock state. Extension
//! actors are spawned lazily by the router and retained for the process
//! lifetime (bounded by the number of distinct extension ids ever locked), so
//! a handle obtained by an acquire handler or its guard can never race with
//! actor eviction and create two actors for one extension.
//!
//! `Release` and `ReleaseWindow` on a request/window id are broadcast by the
//! handlers (or, for the synchronous window-close hook, by the router) because
//! those ids are not scoped to one extension. Each actor applies the command
//! only to its own state, preserving the default handler's per-extension
//! result.
//!
//! ## Limits
//!
//! - The global router is initialized on the first async acquire/release lookup
//!   inside a Tokio runtime and stays on that runtime. Production runs one
//!   long-lived runtime; tests must drive every handler from one shared runtime
//!   (see `Test::Run`).
//! - The synchronous window-close release is enqueued, not awaited; it is
//!   ordered before any later acquire routed through the same router.
//! - A `Guard` cleanup that finds a full mailbox is delivered by a spawned
//!   Tokio task (or a blocking fallback outside Tokio); see
//!   `Runtime::SendSync`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Command;

pub mod LockReactor;

pub mod Router;

pub mod Runtime;

#[cfg(test)]
mod Test;
