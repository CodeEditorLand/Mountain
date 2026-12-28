//! # LibraryMountain::ApplicationState::State::ConfigurationState::OnDidChangeMementoValue: OnDidChangeMementoValue

impl Struct {

	/// Subscribes to memento value-change events for `Scope`.
	///
	/// `Key: None` receives every key in the scope, including clear-all
	/// events whose `Key` is `None`; `Key: Some(key)` receives only events
	/// for that key. Dropping the returned guard unsubscribes the callback;
	/// `Subscription::Unsubscribe` unsubscribes explicitly and idempotently.
	pub fn OnDidChangeMementoValue(
		&self,

		Scope:MementoScope,

		Key:Option<&str>,

		Callback:impl Fn(&Event) + Send + Sync + 'static,
	) -> Subscription {
		self.MementoChangeRegistry.SubscribeValue(
			Scope,

			Key.map(str::to_string),

			Arc::new(Callback),
		)
	}
}

use std::sync::Arc;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Event::Struct as Event,
		Scope::Enum as MementoScope,
		Subscription::Struct as Subscription,
	},
	Struct,
};
