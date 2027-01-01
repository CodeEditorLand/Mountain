//! # LibraryMountain::ApplicationState::State::ConfigurationState::OnDidChangeMementoTarget: OnDidChangeMementoTarget

impl StateConfigurationState {
	/// Subscribes to storage-target metadata changes.
	///
	/// `Scope: None` receives events for both scopes; `Some(scope)` receives
	/// only that scope. The callback receives the scope whose target metadata
	/// changed and can use `GetMementoKeysForTarget` to read the new keys.
	pub fn OnDidChangeMementoTarget(
		&self,

		Scope: Option<MementoScope>,

		Callback: impl Fn(MementoScope) + Send + Sync + 'static,
	) -> Subscription {
		self.MementoChangeRegistry.SubscribeTarget(Scope, Arc::new(Callback))
	}
}

use std::sync::Arc;

use crate::ApplicationState::State::ConfigurationState::{
	MementoChange::{
		Scope::MementoChangeScopeEnum as MementoScope,
		Subscription::MementoChangeSubscription as Subscription,
	},
	StateConfigurationState,
};
