//! # LibraryMountain::IPC::WindServiceHandlers::UserData::UserDataSync::Operations: sync channel operations
//!
//! ## Contract
//!
//! - Each leaf answers one upstream shared-process channel method against the
//!   Land store (`State::WithStore::Fn`) and the shared state
//!   (`State::Shared::Fn`). Every state-changing leaf requires a usable store
//!   (`State::RequireStore::Fn`) and returns `Err` naming the method when none
//!   is configured, so nothing is acknowledged as success without a store.
//! - `InitialData::Fn()`: `[status, conflicts, lastSyncTime]` where status is
//!   `idle` when a usable store exists and `uninitialized` otherwise, conflicts
//!   are always `[]` (the engine that produces conflicts is the stock renderer
//!   engine), and lastSyncTime is the persisted number or `null`.
//! - `Accept::Fn(Arguments)`: validates the upstream
//!   `UserDataSyncServiceChannel` `accept` argument shape (`[syncResource,
//!   resource, content|null, apply]`): `syncResource.resource` is the sync
//!   resource key, `resource` is a URI-shaped object, `content` is a string or
//!   null, `apply` is a boolean or `{ force: boolean }`; the accepted content
//!   is stored in the local version record.
//! - `Replace::Fn(Arguments)`: validates `handle.uri` (URI-shaped) and records
//!   the local content of that handle.
//! - `ResetLocal::Fn()`: clears the local version record and fires
//!   `onDidResetLocal`.
//! - `ResetRemote`/`Reset`/`CleanUpRemoteData`: clear every remote resource and
//!   collection in the store record.
//! - `GetRemoteActivityData`: writes `{ resources: { r: { content, ref, created
//!   } } }` from the store record to the target URI path.
//! - `ExtractActivityData`: reads the JSON activity document at the source URI
//!   path and writes it to the target URI path.
//! - `UpdateAccount`: persists `{ authenticationProviderId, token }` (or clears
//!   with `null`) after checking the provider id is one the store lists.
//! - `SwitchStore`: rejects when the store has `canSwitch: false`; accepts
//!   `stable`/`insiders` when `canSwitch` is true.
//! - `TriggerSync`: when auto-sync is enabled, a store exists and an account
//!   token is present, updates lastSyncTime; otherwise the upstream disabled
//!   no-op `null`.
//! - `AutoSyncTurnOn`: requires a usable store; `AutoSyncTurnOff(everywhere)`:
//!   removes the current machine when an account exists, clears enablement and
//!   clears local state (or the remote store when `everywhere` is true).
//! - machines: `AddCurrentMachine` registers `{ id, name, isCurrent: true }`;
//!   `RemoveCurrentMachine` removes the current one; `RenameMachine(id, name)`
//!   requires a non-empty name; `SetEnablements` requires the current machine
//!   registration.
//! - `RemoteSyncedProfiles`: `[{ profile, ref, created }]` from the store
//!   `profiles` resource content, or `[]` when none.
//! - `MachineIDOf`/`ResolveContent`: the machine of a handle URI and the stored
//!   local content of a resource URI.
//!
//! ## Limits
//!
//! - The merge/sync engine is not here: the stock workbench renderer owns it
//!   and the desktop shared process hosts it upstream; these operations are the
//!   shared-process service surface the desktop workbench calls. No merge
//!   result is invented by Mountain.
//! - Activity extraction copies the store JSON; upstream's activity log format
//!   is not synthesized.

pub mod InitialData;

pub mod HasLocalData;

pub mod HasPreviouslySynced;

pub mod Accept;

pub mod Replace;

pub mod ResetLocal;

pub mod ResetRemote;

pub mod Reset;

pub mod CleanUpRemoteData;

pub mod GetRemoteActivityData;

pub mod ExtractActivityData;

pub mod UpdateAccount;

pub mod SwitchStore;

pub mod TriggerSync;

pub mod AutoSyncTurnOn;

pub mod AutoSyncTurnOff;

pub mod Machines;

pub mod AddCurrentMachine;

pub mod RemoveCurrentMachine;

pub mod RenameMachine;

pub mod SetEnablements;

pub mod RemoteSyncedProfiles;

pub mod MachineIDOf;

pub mod ResolveContent;

pub mod ResourceKey;

pub mod UriString;

pub mod ClearRemote;
