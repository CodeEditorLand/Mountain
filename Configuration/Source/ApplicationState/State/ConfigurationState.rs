//! # LibraryMountain::ApplicationState::State::ConfigurationState: configuration and memento state
//!
//! ## Contract
//!
//! - `StateConfigurationState`: holds merged global and workspace configuration
//!   JSON, the in-memory `Memory` target layer, and global and workspace
//!   memento maps.
//! - Two storage modes share the same public read surface:
//!   - Default (`not(feature = "ReactorConfiguration")`): the three
//!     configuration trees are `Arc<Mutex<serde_json::Value>>` cells mutated
//!     under a `parking_lot::Mutex`; every writer is synchronous.
//!   - `ReactorConfiguration`: each tree is owned by its own independent typed
//!     reactor (`Reactor::ConfigurationReactor::ConfigurationReactor`) and
//!     reached through a cheaply cloneable per-scope handle
//!     (`Reactor::Handle::Handle`). There is no `Arc<Mutex<Value>>` in this
//!     path. Reads take the latest immutable `Arc<serde_json::Value>` snapshot
//!     from `Reactor::Latest` with no lock; writes are typed `Replace { value,
//!     reply }` commands sent to the owning scope's actor, which replaces its
//!     owned tree, publishes a new snapshot and then replies. The three scopes
//!     have three actors and never share a tree.
//! - `Default` never spawns a task: a reactor-mode handle starts with an
//!   empty-object snapshot and lazily starts its actor on the first async
//!   write, so `ConfigurationState::default()` is valid outside a Tokio
//!   runtime. The actor is the sole mutator of its tree after start; its
//!   initial state is the handle's snapshot at start.
//! - `SetGlobalValue(<path>, <value>) -> ()`: writes a dot-separated path via
//!   `MergedConfigurationStateDTO::SetValue`, creating nested objects and
//!   storing the value under the final segment of its parent.
//! - Default mode `MUST` mutate the locked configuration tree in place: the
//!   tree is moved into the DTO and put back, never cloned (mechanism:
//!   `std::mem::take`). Reactor mode instead reads the latest snapshot, applies
//!   the same DTO logic to a clone and awaits a `Replace` command through the
//!   scope handle (write updates through one handle are ordered so concurrent
//!   read-modify-write updates do not lose keys).
//! - Refuses an empty path or a path deeper than 50 dots in `SetGlobalValue`:
//!   logs a warning and leaves the configuration unchanged (mechanism: `match`
//!   on `Result`).
//! - `with_memory<R>(<closure>) -> R` / `GetMemoryConfiguration` /
//!   `SetMemoryConfiguration`: expose the in-memory configuration layer written
//!   by `ConfigurationTarget.Memory`; `Loading::Fn` merges it on top of the
//!   disk layers so a memory override survives every later disk write or
//!   re-merge.
//! - `MUST` expose global and workspace configuration, memento get/set/clear
//!   and whole-map replace helpers.
//! - `with_global<R>(<closure>) -> R` / `with_workspace<R>(<closure>) -> R` /
//!   `with_memory<R>(<closure>) -> R`: synchronous in both modes. Default mode
//!   runs the closure with the locked tree; reactor mode runs it with the
//!   latest immutable snapshot. Neither clones the whole tree;
//!   `GetGlobalConfiguration`/`GetWorkSpaceConfiguration`/
//!   `GetMemoryConfiguration` clone out through them, and hot paths read
//!   through the closure instead of cloning the whole tree.
//! - `GetGlobalValue` is synchronous in both modes and looks up a literal
//!   top-level key on the current global snapshot.
//! - `ReactorMementos` (opt-in): each memento scope (global and workspace) is
//!   owned by its own independent typed reactor
//!   (`ReactorMemento::MementoReactor`) and reached through a cheaply cloneable
//!   per-scope handle (`ReactorMemento::Handle::Handle`). There is no
//!   `Arc<BBTreeMap>` in this path. Reads (`GetGlobalMemento`,
//!   `GetWorkSpaceMemento`, `GetGlobalMementoValue`,
//!   `GetWorkSpaceMementoValue`) borrow the latest immutable `Arc<Snapshot>`
//!   from `Reactor::Latest` with no lock and keep their synchronous signatures.
//!   Writes (`SetGlobalMemento`, `SetWorkSpaceMemento`,
//!   `SetGlobalMementoValue`, `SetWorkSpaceMementoValue`, `ClearGlobalMemento`,
//!   `ClearWorkSpaceMemento`, `ClearWorkSpaceMementoValue`) are typed commands
//!   sent to the owning scope's actor and are `async fn` under this feature.
//!   The global and workspace scopes have two actors and never share a map.
//! - Default `Handle::new`-equivalent construction never spawns a task: a
//!   reactor-mode handle starts with an empty snapshot and lazily starts its
//!   actor on the first async write, so `ConfigurationState::default()` is
//!   valid outside a Tokio runtime. The actor is the sole mutator of its map
//!   after start; its initial state is the handle's snapshot at start.
//! - Memento change events (`OnDidChangeMementoValue`): every mutation through
//!   the memento writers (`SetMementoValue`, `ClearMementoValue`,
//!   `ReplaceMementoValues`, `ClearAllMementoValues`, the target-aware
//!   `Set*MementoValueWithTarget`/`ClearGlobalMementoValue` helpers,
//!   `StoreImmediately*`, and the existing `Set*Memento*`/`Clear*Memento*`
//!   writers) publishes a typed event from a per-state
//!   `MementoChange::Registry` after the write is applied, in both default and
//!   `ReactorMementos` modes. Events carry scope, key (`None` for clear-all),
//!   target metadata, external flag, old/new values and kind. Subscribers
//!   filter by scope and optional key and receive a
//!   `MementoChange::Subscription::MementoChangeSubscription` guard that
//!   unsubscribes on drop. Same-value writes emit no value event, clearing a
//!   missing key emits no event, whole-map replacement emits per-key
//!   `Set`/`Clear` events for keys whose presence or value changed, and
//!   clear-all emits one event with `Key: None` when the scope had entries (VS
//!   Code storageService semantics). The old value/map recorded in every event
//!   is captured atomically with the write: in default mode under the
//!   registry's mutation gate, and under `ReactorMementos` inside the owning
//!   actor's typed write command. A write rejected by a closed reactor actor
//!   publishes no event.
//! - Storage-target metadata (`MementoChange::Target::Enum::{Machine, User}`)
//!   lives in a sidecar in the same registry, keyed by scope and memento key,
//!   so the `BBTreeMap<String, Value>` snapshot shape is unchanged.
//!   `GetMementoKeys` is unfiltered; `GetMementoKeysForTarget` returns only
//!   keys whose recorded target matches and that are still present. Targeted
//!   writes record metadata, legacy untargeted writes drop it, and a raw write
//!   of `TARGET_KEY` (`__$__targetStorageMarker`) parses VS Code's JSON marker
//!   map and resets metadata, emitting `OnDidChangeMementoTarget`.
//! - `StoreImmediately*` writes a value with target metadata (or removes the
//!   key when passed `None`) and awaits `FlushMemento`, which awaits registered
//!   persistence flush hooks (`RegisterMementoFlushHook`) in registration
//!   order.
//!
//! - With `ReactorConfiguration`, the writers `SetGlobalConfiguration`,
//!   `SetWorkSpaceConfiguration`, `SetMemoryConfiguration`, `SetGlobalValue`
//!   and `ConfigurationProvider::UpdateValue::UpdateMemoryConfiguration::Fn`
//!   are `async fn`: each awaits its scope actor's replace reply; without the
//!   feature, their default-mode signatures and bodies are unchanged. The
//!   async callers (`ConfigurationProvider::Loading::Load::Fn` and
//!   `ConfigurationProvider::UpdateValue::UpdateConfigurationValue::Fn`) are
//!   updated in both modes.
//! - With `ReactorMementos`, the memento writers `SetGlobalMemento`,
//!   `SetWorkSpaceMemento`, `SetGlobalMementoValue`,
//!   `SetWorkSpaceMementoValue`, `ClearGlobalMemento`, `ClearWorkSpaceMemento`
//!   and `ClearWorkSpaceMementoValue` are `async fn`: each awaits its scope
//!   actor's reply; without the feature, their default-mode signatures and
//!   bodies are unchanged. Memento readers keep their synchronous signatures
//!   in both modes; direct storage consumers use the handle's snapshot reads
//!   and async commands.
//!
//! ## Limits
//!
//! - `GetGlobalValue` looks up a literal top-level key, not a dot path.
//! - `MemoryConfiguration` is process-local and is not persisted; it is cleared
//!   only when the process exits.
//! - Reactor mode starts one Tokio task per scope at most, on the first async
//!   write through that scope's handle; a scope that is only read never starts
//!   a task.
//! - Memento change events and target metadata cover mutations made through
//!   `ConfigurationState` memento APIs. Direct mutations of the public
//!   `MementoGlobalStorage`/`MementoWorkSpaceStorage` maps or
//!   `ReactorMemento::Handle` commands (including StorageProvider's debounced
//!   writes) bypass the registry; StorageProvider keeps emitting its own
//!   `sky://storage/changed` notifications.
//! - `FlushMemento` only awaits registered hooks; `ConfigurationState` owns no
//!   disk paths. The boot/shutdown owner wires persistence (`MementoStore` over
//!   `Hosted::Persistence`, including queued StorageProvider snapshots) through
//!   `RegisterMementoFlushHook`.
//! - `Last_Known_Menubar_Data::Key`/`Last_Known_Menubar_Data::Value` are the
//!   one owner of the cached menubar template memento value; the keys are
//!   global, read through `GetGlobalMementoValue`/written through
//!   `SetGlobalMementoValue` (default mode synchronous, `ReactorMementos`
//!   async).
//! - Listener callbacks run synchronously on the mutating thread after the
//!   write; a slow callback delays the writer that published the event.
//!
//! Implementation detail: `ReplaceMemento` is a private helper used only by the
//! default-mode `StateConfigurationState` memento methods in this module.

/// Configuration and storage state.
#[derive(Clone)]
pub struct StateConfigurationState {
	/// Merged global configuration from all sources.
	///
	/// Default mode: shared locked tree. `ReactorConfiguration`: handle to
	/// the global scope's own reactor.
	#[cfg(not(feature = "ReactorConfiguration"))]
	pub GlobalConfiguration: Arc<Mutex<serde_json::Value>>,

	/// Merged global configuration from all sources.
	///
	/// `ReactorConfiguration` mode: per-scope handle reading the global
	/// reactor's latest immutable snapshot and sending it replace commands.
	#[cfg(feature = "ReactorConfiguration")]
	pub GlobalConfiguration: Reactor::Handle::Handle,

	/// Merged workspace configuration from all sources.
	///
	/// Default mode: shared locked tree. `ReactorConfiguration`: handle to
	/// the workspace scope's own reactor.
	#[cfg(not(feature = "ReactorConfiguration"))]
	pub WorkspaceConfiguration: Arc<Mutex<serde_json::Value>>,

	/// Merged workspace configuration from all sources.
	///
	/// `ReactorConfiguration` mode: per-scope handle reading the workspace
	/// reactor's latest immutable snapshot and sending it replace commands.
	#[cfg(feature = "ReactorConfiguration")]
	pub WorkspaceConfiguration: Reactor::Handle::Handle,

	/// In-memory configuration overrides written with the `Memory` target.
	/// Merged on top of the disk layers on every re-merge and read.
	///
	/// Default mode: shared locked tree. `ReactorConfiguration`: handle to
	/// the memory scope's own reactor.
	#[cfg(not(feature = "ReactorConfiguration"))]
	pub MemoryConfiguration: Arc<Mutex<serde_json::Value>>,

	/// In-memory configuration overrides written with the `Memory` target.
	/// Merged on top of the disk layers on every re-merge and read.
	///
	/// `ReactorConfiguration` mode: per-scope handle reading the memory
	/// reactor's latest immutable snapshot and sending it replace commands.
	#[cfg(feature = "ReactorConfiguration")]
	pub MemoryConfiguration: Reactor::Handle::Handle,

	/// Global memento storage for crash recovery.
	///
	/// Default mode: shared concurrent map. `ReactorMementos`: handle to the
	/// global memento scope's own reactor.
	#[cfg(not(feature = "ReactorMementos"))]
	pub MementoGlobalStorage: Arc<BBTreeMap<String, serde_json::Value>>,

	/// Workspace memento storage for crash recovery.
	///
	/// Default mode: shared concurrent map. `ReactorMementos`: handle to the
	/// workspace memento scope's own reactor.
	#[cfg(not(feature = "ReactorMementos"))]
	pub MementoWorkSpaceStorage: Arc<BBTreeMap<String, serde_json::Value>>,

	/// Global memento storage for crash recovery.
	///
	/// `ReactorMementos` mode: per-scope handle reading the global memento
	/// reactor's latest immutable snapshot and sending it typed commands.
	#[cfg(feature = "ReactorMementos")]
	pub MementoGlobalStorage: ReactorMemento::Handle::Handle,

	/// Workspace memento storage for crash recovery.
	///
	/// `ReactorMementos` mode: per-scope handle reading the workspace memento
	/// reactor's latest immutable snapshot and sending it typed commands.
	#[cfg(feature = "ReactorMementos")]
	pub MementoWorkSpaceStorage: ReactorMemento::Handle::Handle,

	/// Per-state memento change listeners, storage-target metadata sidecars
	/// and persistence flush hooks shared by both storage modes.
	pub MementoChangeRegistry:
		Arc<MementoChange::Registry::MementoChangeRegistryRow>,
}

#[cfg(not(feature = "ReactorMementos"))]
mod ReplaceMemento;

/// Scoped memento change events, target metadata and flush hooks.
pub mod MementoChange;

#[cfg(not(feature = "ReactorMementos"))]
mod MementoMap;

#[cfg(feature = "ReactorMementos")]
mod MementoHandle;

mod MementoEntries;

pub mod ImplDefault;

pub mod with_global;

pub mod with_workspace;

pub mod with_memory;

pub mod GetGlobalConfiguration;

pub mod SetGlobalConfiguration;

pub mod GetWorkSpaceConfiguration;

pub mod SetWorkSpaceConfiguration;

pub mod GetMemoryConfiguration;

pub mod SetMemoryConfiguration;

pub mod GetGlobalValue;

pub mod SetGlobalValue;

pub mod GetGlobalMemento;

pub mod SetGlobalMemento;

pub mod GetGlobalMementoValue;

pub mod SetGlobalMementoValue;

pub mod GetWorkSpaceMemento;

pub mod SetWorkSpaceMemento;

pub mod GetWorkSpaceMementoValue;

pub mod SetWorkSpaceMementoValue;

pub mod ClearWorkSpaceMementoValue;

pub mod ClearGlobalMemento;

pub mod ClearWorkSpaceMemento;

pub mod OnDidChangeMementoValue;

pub mod OnDidChangeMementoTarget;

pub mod RegisterMementoFlushHook;

pub mod FlushMemento;

pub mod GetMementoKeys;

pub mod GetMementoKeysForTarget;

pub mod GetGlobalMementoKeys;

pub mod GetGlobalMementoKeysForTarget;

pub mod GetWorkSpaceMementoKeys;

pub mod GetWorkSpaceMementoKeysForTarget;

pub mod SetMementoValue;

pub mod ClearMementoValue;

pub mod ReplaceMementoValues;

pub mod ClearAllMementoValues;

pub mod SetGlobalMementoValueWithTarget;

pub mod SetWorkSpaceMementoValueWithTarget;

pub mod ClearGlobalMementoValue;

pub mod StoreImmediatelyMementoValue;

pub mod StoreImmediatelyGlobalMementoValue;

pub mod StoreImmediatelyWorkSpaceMementoValue;

/// The `lastKnownMenubarData` global memento key that caches the native menu
/// template (upstream `Menubar.lastKnownMenubarStorageKey`).
pub mod Last_Known_Menubar_Data;

/// Per-scope typed configuration reactors (only compiled under
/// `ReactorConfiguration`).
#[cfg(feature = "ReactorConfiguration")]
pub mod Reactor;

/// Per-scope typed memento reactors (only compiled under `ReactorMementos`).
#[cfg(feature = "ReactorMementos")]
pub mod ReactorMemento;

use std::sync::Arc;

#[cfg(not(feature = "ReactorMementos"))]
use bbtree::BBTreeMap;
#[cfg(not(feature = "ReactorConfiguration"))]
use parking_lot::Mutex;

use crate::{
	ApplicationState::DTO::Workspace::MergedConfigurationStateDTO::WorkspaceMergedConfigurationStateDTO as MergedConfigurationStateDTO,
	dev_log,
};
