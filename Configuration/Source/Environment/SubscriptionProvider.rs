//! # LibraryMountain::Environment::SubscriptionProvider: process-local subscription registry
//!
//! ## Contract
//!
//! - `Subscribe(Channel, ListenerHandle)`: records `ListenerHandle` as a
//!   subscriber of `Channel`; re-subscribing the same handle is idempotent.
//!   Recording a handle never registers a delivery callback and never causes an
//!   event to be sent to it.
//! - `Unsubscribe(Channel, ListenerHandle)`: removes one subscriber.
//! - `IsSubscribed(Channel, ListenerHandle) -> bool` and
//!   `Subscribers(Channel) -> Vec<u32>`: read the recorded subscriptions.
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

use std::{
	collections::{BTreeMap, BTreeSet},
	sync::OnceLock,
};

use parking_lot::Mutex;

/// Channel -> set of listener handles.
static Subscriptions:OnceLock<Mutex<BTreeMap<String, BTreeSet<u32>>>> =
	OnceLock::new();

/// Returns the initialised subscription map.
fn Registry() -> &'static Mutex<BTreeMap<String, BTreeSet<u32>>> {
	Subscriptions.get_or_init(|| Mutex::new(BTreeMap::new()))
}

/// Records `ListenerHandle` as a subscriber of `Channel` in the reserved
/// registry; recording never schedules or delivers an event.
pub fn Subscribe(Channel:&str, ListenerHandle:u32) {
	Registry()
		.lock()
		.entry(Channel.to_string())
		.or_default()
		.insert(ListenerHandle);
}

/// Removes `ListenerHandle` from `Channel`.
pub fn Unsubscribe(Channel:&str, ListenerHandle:u32) {
	let mut Guard = Registry().lock();

	if let Some(Handles) = Guard.get_mut(Channel) {
		Handles.remove(&ListenerHandle);

		if Handles.is_empty() {
			Guard.remove(Channel);
		}
	}
}

/// Returns whether `ListenerHandle` is recorded for `Channel` (diagnostic
/// reader; not consulted for delivery).
pub fn IsSubscribed(Channel:&str, ListenerHandle:u32) -> bool {
	Registry()
		.lock()
		.get(Channel)
		.map(|Handles| Handles.contains(&ListenerHandle))
		.unwrap_or(false)
}

/// Returns every listener handle recorded for `Channel` (diagnostic reader;
/// not consulted for delivery).
pub fn Subscribers(Channel:&str) -> Vec<u32> {
	Registry()
		.lock()
		.get(Channel)
		.map(|Handles| Handles.iter().copied().collect())
		.unwrap_or_default()
}

/// Drops every subscription for `Channel`.
pub fn Clear(Channel:&str) { Registry().lock().remove(Channel); }

/// Drops every recorded subscription on every channel; called when the Cocoon
/// host is spawned or killed.
pub fn ClearAll() { Registry().lock().clear(); }

/// Returns every channel with at least one recorded subscription (diagnostic
/// reader; not consulted for delivery).
pub fn Channels() -> Vec<String> {
	Registry().lock().keys().cloned().collect()
}
