//! # LibraryMountain::Binary::Main::AppLifecycle::MementoFlush: boot registration of the memento persistence flush hook
//!
//! ## Contract
//!
//! - `Fn(&Arc<ApplicationState>)`: registers the persistence flush hook and
//!   stores its `Subscription` guard in the process-wide `Registration` slot,
//!   replacing any previous guard so the hook lives for the application
//!   lifetime. Called from `Support::Memento::Fn` after `GlobalMementoPath` is
//!   published and the global memento is hydrated.
//! - `Register(&Arc<ApplicationState>) -> Subscription`: registers a hook that
//!   captures only a `Weak<ApplicationState>`. Each `FlushMemento` /
//!   `StoreImmediately*` call upgrades it, then awaits `PersistMementos::Fn`
//!   (owner flush of queued snapshots plus serialized global/workspace
//!   `MementoStore` writes); if the state is already gone the hook is a no-op.
//! - `MUST` not hold a strong `Arc<ApplicationState>` in the hook: the hook is
//!   stored in `ConfigurationState::MementoChangeRegistry`, which lives inside
//!   `ApplicationState`; a strong reference would be an uncollectable cycle.
//!
//! ## Limits
//!
//! - `Fn` replaces the previous guard: calling it twice keeps only the newest
//!   hook registered. Production calls it once during boot.
//! - Disk save failures are logged inside `PersistMementos::Fn` and never
//!   surface through `FlushMemento`'s `()` output.

/// Registers the memento persistence hook and keeps its guard alive.
pub fn Fn(app_state:&Arc<ApplicationState>) {

	let Guard = Register(app_state);

	let mut Slot = M!(Locked(Registration));

	*Slot = Some(Guard);

	dev_log!(
		"lifecycle",

		"[Lifecycle] [MementoFlush] Registered memento persistence flush hook"
	);
}

/// Registers a persistence flush hook for `app_state` and returns its
/// unregister guard. The hook holds only a `Weak<ApplicationState>`.
pub fn Register(app_state:&Arc<ApplicationState>) -> Subscription {

	let WeakState = Arc::downgrade(app_state);

	app_state.Configuration.RegisterMementoFlushHook(
		move || -> Pin<Box<dyn Future<Output = ()> + Send>> {
			let WeakState = Weak::clone(&WeakState);

			Box::pin(async move {
				if let Some(AppState) = WeakState.upgrade() {
					crate::RunTime::Shutdown::PersistMementos::Fn(
						AppState.as_ref(),
					)
					.await;
				}
			})
		},
	)
}

/// Process-wide guard keeping the boot-registered flush hook alive.
static Registration:std::sync::Mutex<Option<Subscription>> =
	std::sync::Mutex::new(None);

#[cfg(test)]
#[path = "MementoFlush/Test.rs"]
mod Test;

use std::{
	future::Future,
	pin::Pin,
	sync::{Arc, Weak},
};

use crate::{
	ApplicationState::State::{
		ApplicationState::StateApplicationState as ApplicationState,
		ConfigurationState::MementoChange::Subscription::MementoChangeSubscription as Subscription,
	},
	dev_log,
};
