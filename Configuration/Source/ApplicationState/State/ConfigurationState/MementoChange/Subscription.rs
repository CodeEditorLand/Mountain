//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Subscription: subscription guard

use std::sync::{
	Weak,
	atomic::{AtomicBool, Ordering},
};

use super::Registry::MementoChangeRegistryRow as Registry;

/// Guard returned by memento subscription registration.
///
/// Dropping the guard unsubscribes the callback or flush hook. `Unsubscribe`
/// is idempotent and can be called explicitly.
pub struct MementoChangeSubscription {
	/// Registry the subscription belongs to; `Weak` so the guard never keeps
	/// the registry alive.
	Registry: Weak<Registry>,

	/// Identifier of the listener or hook entry in the registry.
	ID: u64,

	/// Whether this guard has already unsubscribed.
	Active: AtomicBool,
}

impl MementoChangeSubscription {
	/// Creates an active guard for entry `ID` in `Registry`.
	pub(crate) fn new(Registry: Weak<Registry>, ID: u64) -> Self {
		Self { Registry, ID, Active: AtomicBool::new(true) }
	}

	/// Removes the subscription from its registry. Idempotent.
	pub fn Unsubscribe(&self) {
		if self.Active.swap(false, Ordering::SeqCst) {
			if let Some(Registry) = self.Registry.upgrade() {
				Registry.Unsubscribe(self.ID);
			}
		}
	}
}

impl Drop for MementoChangeSubscription {
	fn drop(&mut self) { self.Unsubscribe(); }
}
