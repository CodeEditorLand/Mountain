//! # LibraryMountain::ApplicationState::State::ConfigurationState::RegisterMementoFlushHook: RegisterMementoFlushHook

impl Struct {

	/// Registers a persistence flush hook awaited by `FlushMemento` and
	/// `StoreImmediately*`. Dropping the returned guard unregisters it.
	pub fn RegisterMementoFlushHook(
		&self,

		Hook:impl Fn() -> Pin<Box<dyn Future<Output = ()> + Send>>
		+ Send
		+ Sync
		+ 'static,
	) -> Subscription {
		let Hook:FlushHook::Type = Arc::new(Hook);

		self.MementoChangeRegistry.RegisterFlushHook(Hook)
	}
}

use std::{future::Future, pin::Pin, sync::Arc};

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{FlushHook, Subscription::Struct as Subscription},
	Struct,
};
