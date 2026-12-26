//! # LibraryMountain::ApplicationState::State::ConfigurationState::MementoChange::Subscription: subscription guard

use std::sync::{
	Weak,
	atomic::{AtomicBool, Ordering},
};

use super::Registry::Struct as Registry;

/// Guard returned by memento subscription registration.
///
/// Dropping the guard unsubscribes the callback or flush hook. `Unsubscribe`
/// is idempotent and can be called explicitly.
pub struct Struct {
	/// Registry the subscription belongs to; `Weak` so the guard never keeps
	/// the registry alive.
	Registry:Weak<Registry>,

	/// Identifier of the listener or hook entry in the registry.
	Id:u64,

	/// Whether this guard has already unsubscribed.
	Active:AtomicBool,
}

impl Struct {
	/// Creates an active guard for entry `Id` in `Registry`.
	pub(crate) fn new(Registry:Weak<Registry>, Id:u64) -> Self {
		Self { Registry, Id, Active:AtomicBool::new(true) }
	}

	/// Removes the subscription from its registry. Idempotent.
	pub fn Unsubscribe(&self) {
		if self.Active.swap(false, Ordering::SeqCst) {
			if let Some(Registry) = self.Registry.upgrade() {
				Registry.Unsubscribe(self.Id);
			}
		}
	}
}

impl Drop for Struct {
	fn drop(&mut self) { self.Unsubscribe(); }
}
