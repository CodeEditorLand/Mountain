//! # CreateEffectForRequest::FileWatcher: the file-watcher methods
//!
//! ## Contract
//!
//! - `Matches::Fn(&str) -> bool`: true for `FileWatcher.Watch`, `Unwatch`,
//!   `WatchStatus`, `Register`, `Unregister` and the MainThread
//!   `FileSystemEventService` methods `watch` and `unwatch`.
//! - `CreateEffect::Fn<R:Runtime>(&str, Value) -> Option<Result<MappedEffect,
//!   String>>`: builds the effect for every method `Matches::Fn` accepts.
//! - `Register` MUST accept a string or number handle, a recursive flag
//!   defaulting true and a non-empty pattern filter; `Unregister` MUST accept
//!   the same handle shapes.
//! - `Watch` MUST accept `[root, options?]` where `options` is a boolean
//!   recursive flag or `{ recursive?, pattern?, excludes?, ignoreCreateEvents?,
//!   ignoreChangeEvents?, ignoreDeleteEvents?, filter? }`; it allocates a
//!   process-unique `watch-<n>` handle and registers it through
//!   `MountainEnvironment::RegisterFilteredWatcher` (which delegates to
//!   `Common::FileSystem::Watcher::ContractWatcher` and records the per-handle
//!   ignore flags), returning the handle string.
//! - `Register`, `Watch` and `watch` MUST carry the `ignoreCreateEvents` /
//!   `ignoreChangeEvents` / `ignoreDeleteEvents` flags from the options object,
//!   and `watch` MUST also map the correlated `filter` bitmask
//!   (`FileChangeFilter`: UPDATED=2, ADDED=4, DELETED=8) to those flags so the
//!   provider honors them when emitting events.
//! - `Unwatch` is the handle-taking alias of `Unregister`.
//! - `WatchStatus` MUST report live watcher state from
//!   `Environment::FileWatcherProvider::State::Watchers::WatcherState::WatchersWatcherState`:
//!   for a handle `{ handle, active, aliasOf }`, otherwise `{ count, primaries,
//!   aliases }`.
//! - Refuses a method outside the list with `Matches == false` and
//!   `CreateEffect == None` (mechanism: `match`).
//!
//! ## Limits
//!
//! - `WatchStatus` reports the provider registry, so watchers registered by
//!   `Register`, `Watch` and Wind's `file:watch` are all counted; it cannot
//!   report an OS-level failure that happened after registration.
//! - For `file:`/bare paths, `watch` registers under the session-stable handle
//!   `fs-event-<session>` and `unwatch` removes the same handle; both delegate
//!   to `Common::FileSystem::Watcher::ContractWatcher`. Provider schemes go
//!   through the `Bridge::Watch::Watch::Fn`/`Bridge::Watch::Unwatch::Fn` table
//!   instead (see the provider-scheme contract above).
//! - The vanilla extension host filters `ignore*Events` locally and does not
//!   transmit them through uncorrelated `$watch`; Mountain carries them when a
//!   caller supplies the flags explicitly (legacy `Watch`/`Register`, a
//!   workbench registration) or supplies the correlated `filter` mask.
//! - `Watch` does not emit its own `sky://` event: the provider's forwarder
//!   already emits `sky://vfs/fileChange` and `$fileWatcher:event` to Cocoon
//!   for every registered watcher (the Cocoon payload is the vanilla `{
//!   created, changed, deleted, session? }` shape).
//! - `Watch` allocates handles from its own counter (`watch-<n>`) so they can
//!   never collide with Wind's numeric `file:watch` handles.
//! - `watch`/`unwatch` register local `FileWatcherProvider` watchers for
//!   `file:` URIs and bare paths. A provider scheme (`vscode-vfs:`, `memfs:`,
//!   ...) is looked up with `Environment::FileSystemProvider::Registry::Lookup`
//!   and forwarded through `Bridge::Watch::Watch::Fn` /
//!   `Bridge::Watch::Unwatch::Fn` (`fs.watch` / `fs.unwatch` ->
//!   `ExtHostFileSystem.$watch` / `$unwatch`) instead of touching local disk.
//!   The ext-host session is a random `f64`, while `Bridge::Watch::Watch::Fn`
//!   takes a `u64`: each ext-host session is mapped to a monotonic numeric
//!   session and remembered in a session -> provider-watch table so `unwatch`
//!   can address the same provider session. An unregistered provider scheme is
//!   refused with `Err(String)`.
//! - `EmitProviderFileEvents::Fn(Handle, Changes)` fans a provider change batch
//!   (`MainThreadFileSystemShape.$onFileSystemChange`) to every correlated
//!   provider watch on that handle as `$onFileEvent` with the original ext-host
//!   session, so `ExtHostFileSystemEventService` watchers on provider schemes
//!   fire; uncorrelated provider watches surface through the existing
//!   `sky://vfs/fileChange` provider-change emit.
//! - The handle, provider-table, watch-option and URI/path helpers live in the
//!   `Handle`, `Provider`, `Watch` and `Path` category routers.

//! Schema index: this file declares its children and holds no definition of its
//! own.

/// File-watcher method predicate.
#[path = "FileWatcher/Matches.rs"]
pub mod Matches;

/// File-watcher effect constructor.
#[path = "FileWatcher/CreateEffect.rs"]
pub mod CreateEffect;

/// Provider-scheme file event fan-out.
#[path = "FileWatcher/EmitProviderFileEvents.rs"]
pub mod EmitProviderFileEvents;

/// Watch handle and handle coercion helpers.
#[path = "FileWatcher/Handle.rs"]
pub mod Handle;

/// Provider-scheme watch table and session helpers.
#[path = "FileWatcher/Provider.rs"]
pub mod Provider;

/// Watch option, filter and registry helpers.
#[path = "FileWatcher/Watch.rs"]
pub mod Watch;

/// Watch resource URI and path helpers.
#[path = "FileWatcher/Path.rs"]
pub mod Path;
