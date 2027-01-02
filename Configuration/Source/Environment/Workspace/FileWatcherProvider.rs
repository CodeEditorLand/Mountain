//! # LibraryMountain::Environment::Workspace::FileWatcherProvider: `FileSystem::Watcher::ContractWatcher` for `MountainEnvironment`
//!
//! ## Contract
//!
//! - `FileSystem::Watcher::ContractWatcher` for `MountainEnvironment`:
//!   `notify`-based watchers feed a single forwarder task that sends
//!   `$fileWatcher:event` notifications to `cocoon-main` and emits
//!   `sky://vfs/fileChange`; events are debounced per `(handle, path, kind)`
//!   for 100 ms. The Cocoon payload is the vanilla `FileSystemEvents` shape (`{
//!   created, changed, deleted }` per-kind `file:` URI arrays plus `session`
//!   for `fs-event-<session>` handles) with `handle`, `kind` and `path`
//!   retained as legacy-compatible alias fields; the Sky payload stays the
//!   legacy `{ handle, kind, path }` object. Cocoon's `Protocol/Reverse` adapts
//!   both `$fileWatcher:event` and vanilla `$onFileEvent` to
//!   `ExtHostFileSystemEventService.$onFileEvent(events)`.
//! - State machine: `RegisterWatcher`/`RegisterFilteredWatcher` records a
//!   handle (primary, alias or deferred) with its base `Root` and
//!   `WatchFilter`; an event is emitted only for a live handle whose path is
//!   within its root and whose kind is not ignored; `UnregisterWatcher`
//!   disposes the handle (and, for a primary, its aliases). Events for an
//!   unknown/disposed handle or outside the root are dropped with an explicit
//!   warning; unknown unwatch stays an idempotent no-op with a warning.
//! - `MUST` honor `ignoreCreateEvents`/`ignoreChangeEvents`/
//!   `ignoreDeleteEvents` per recipient handle (`WatchFilter`); the vanilla
//!   extension host also filters ignore flags locally because uncorrelated
//!   `$watch` does not transmit them.
//! - `MUST` deduplicate watchers with the same `(root, recursive, pattern)`
//!   triple, aliasing later handles to the primary watcher.
//! - `MUST` treat a watch on an absent path as deferred: record the
//!   registration, log and return `Ok(())` without a live OS watcher, and
//!   re-arm it through `RegisterWatcher` once the path appears.
//! - Refuses watcher creation and non-absent watch failures (mechanism:
//!   `Result` returning `Unknown`); unwatch of an unknown handle is a no-op.
//!
//! ## Limits
//!
//! - The event queue is bounded (4096); excess events are dropped by
//!   `try_send`.
//! - Deferred watchers are re-armed by a 500 ms existence poll per deferred
//!   handle; a path that never appears keeps one lightweight task alive until
//!   `UnregisterWatcher` removes the handle. Dedup/alias handling does not
//!   apply while a registration is still deferred.
//! - A primary unregister disposes its aliases too (they share the single OS
//!   watcher); an alias is not promoted to primary. An extension that aliased a
//!   disposed primary must register again.
//! - Cocoon notifications are coalesced per session and at most one
//!   session-less broadcast is sent per OS event; Sky still receives one legacy
//!   payload per recipient handle.
//! - Base-root matching compares normalized path text (separators, case on
//!   Windows/macOS and `\\?\` prefixes normalized); a symlinked root whose OS
//!   event path is reported under a different canonical spelling is treated as
//!   outside the root and dropped.
//!
//! Cohesive mechanism: WatcherEntry, WatchFilter, WatcherState, the forwarder
//! task and the FileSystem::Watcher::ContractWatcher impl share process-wide
//! watcher state.

pub mod Contract;

pub mod Events;

pub mod Methods;

pub mod State;

#[cfg(test)]
mod Test;
