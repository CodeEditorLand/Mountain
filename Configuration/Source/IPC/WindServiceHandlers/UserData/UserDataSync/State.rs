//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::State: shared-process sync state
//!
//! ## Contract
//!
//! - One process-wide state (`Shared::Fn` returns
//!   `&'static LazyLock<parking_lot::Mutex<State>>`) owns the desktop
//!   shared-process sync state: the configured store, the account, the machine
//!   registry, the operation table and the auto-sync enablement. Every
//!   `UserDataSync::Route` arm delegates here.
//! - `StoreConfiguration`, `Account`, `Machine`, `Operation`, `State` are the
//!   typed rows of the shared state (no stringly bags).
//! - `Product::Fn() -> Option<serde_json::Map<String, Value>>`: the compiled
//!   `Element/Sky/Public/product.json` object.
//! - `ActiveStore::Fn() -> Option<StoreConfiguration>`: reads the store Land
//!   product.json advertises (`configurationSync.store`: `url`, `stableUrl`,
//!   `insidersUrl`, `canSwitch`, `authenticationProviders`); `None` when the
//!   product has no store object or no `url`.
//! - `UsableStore::Fn() -> Option<StoreConfiguration>`: the active store only
//!   when its URL names a store Land hosts (`StoreRoot::IsLandStore::Fn`).
//! - `RequireStore::Fn(Method: &str) -> Result<StoreConfiguration, String>`:
//!   `Err` naming the method when no usable store is configured.
//! - `WithStore::Fn(Method, Apply) -> Result<T, String>`: runs one
//!   load-modify-save transaction on the Land store record through
//!   `StoreRecord::Open::Fn` -> `Hosted::Persistence::Store::Modify`; the record
//!   has `version`, `session`, `resources` (resource key -> `{ content, ref,
//!   created }`) and `collections` (collection id -> resource key map).
//! - `Persisted::Load::Fn` / `Persisted::Fn`: read and write `{ account,
//!   machines, autoSync, lastSyncTime }` in `<FiddeeRoot>/sync/state.json`
//!   (`land-sync-state` schema).
//! - `Fired::Fn(Name)` / `TakeFired::Fn(Name) -> bool`: records changed-state
//!   labels; the Rest loopback serves request/reply frames only, so state
//!   changes are read back by the next state read rather than pushed.
//! - `AccountOf::Fn` / `MachinesOf::Fn` / `MachineId::Fn` / `Reset::Fn`: read
//!   the account (`null` when none), the machine registry, the current machine
//!   id and reset the state (tests only).
//!
//! ## Limits
//!
//! - Changed-state event emission on the shared-process port is not delivered
//!   by the Rest loopback (no EventFire frames there); the workbench re-reads
//!   state on its own triggers and on channel initialization.
//! - The product store configuration is read once per process (a changed
//!   product.json applies on restart, like the workbench product itself).
//! - The state record is one `Hosted::Persistence` record; large registries
//!   are not sharded.

pub mod StoreConfiguration;

pub mod Account;

pub mod Machine;

pub mod Operation;

pub mod State;

pub mod Shared;

pub mod Reset;

pub mod Fired;

pub mod TakeFired;

pub mod Product;

pub mod ActiveStore;

pub mod UsableStore;

pub mod RequireStore;

pub mod WithStore;

pub mod StatePath;

pub mod StateSchema;

pub mod OpenState;

pub mod Persisted;

pub mod MachineId;

pub mod AccountOf;

pub mod MachinesOf;

use std::sync::LazyLock;

use serde_json::{Value, json};
