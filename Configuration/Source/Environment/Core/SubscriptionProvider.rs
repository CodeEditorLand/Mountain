//! # LibraryMountain::Environment::Core::SubscriptionProvider: process-local subscription registry
//!
//! ## Contract
//!
//! - `Subscribe(Channel, ListenerHandle)`: records `ListenerHandle` as a
//!   subscriber of `Channel`; re-subscribing the same handle is idempotent.
//!   Recording a handle never registers a delivery callback and never causes an
//!   event to be sent to it.
//! - `Unsubscribe(Channel, ListenerHandle)`: removes one subscriber.
//! - `IsSubscribed(Channel, ListenerHandle) -> bool` and `Subscribers(Channel)
//!   -> Vec<u32>`: read the recorded subscriptions.
//! - `Clear(Channel)` and `ClearAll()`: drop subscriptions for one channel or
//!   all channels. `ClearAll()` is called on Cocoon lifecycle boundaries
//!   (`LaunchAndManageCocoonSideCar` before a fresh host is spawned and
//!   `HardKillCocoon` after the host is killed) so records from a dead
//!   extension host never outlive it.
//! - `Channels() -> Vec<String>`: every channel with at least one recorded
//!   subscription.
//! - `MUST` keep every subscription behind one process-wide mutex
//!   (`OnceLock<Mutex<...>>`), so listener bookkeeping is shared by all
//!   `Environment` provider files.
//!
//! ## Model
//!
//! - The registry is **reserved bookkeeping**, not an event bus. The provider
//!   `OnDid*`/`OnWill*` overrides record the `ListenerHandle` the caller passed
//!   and return `Ok(())`; that record is for diagnostics and future host-side
//!   ownership only.
//! - Real event delivery is out-of-band and does not consult this registry:
//!   `sky://` Tauri events to the workbench, Cocoon reverse `$accept*`
//!   notifications and ext-host emitters (for example
//!   `$acceptConfigurationChanged`, `$acceptTerminal*`,
//!   `SendNotificationToSideCar`). A provider override that records a handle
//!   does not promise that a matching event will be delivered to it.
//!
//! ## Limits
//!
//! - Records listener handles only: no payload, emitter, queue or callback.
//!   Nothing publishes to the registry and no delivery path reads it.
//! - No extension ownership: `Subscribe` takes only a channel and a `u32`
//!   handle, so one extension's records cannot be dropped on deactivation.
//!   Cocoon disposes its own extension-host listeners when an extension
//!   deactivates; Mountain clears the reserved records when the Cocoon host is
//!   spawned or killed.
//! - `Subscribers`, `IsSubscribed` and `Channels` have no production readers;
//!   they exist for diagnostics and tests.
//! - Subscriptions are process-local and are not persisted across restarts.
//!
//! ## Categories
//!
//! - `Model` owns the subscription map: `Subscriptions`.
//! - `Access` groups the registry accessor and subscription operations:
//!   `Registry`, `Subscribe`, `Unsubscribe`, `IsSubscribed`, `Subscribers`,
//!   `Clear`, `ClearAll` and `Channels`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`SubscriptionProvider::<Child>`) remains valid.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.

#[path = "SubscriptionProvider/Model.rs"]
pub mod Model;

#[path = "SubscriptionProvider/Access.rs"]
pub mod Access;

pub use Model::*;

pub use Access::*;
