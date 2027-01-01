//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::UnregisterDebugConfigurationProviderByHandle: UnregisterDebugConfigurationProviderByHandle

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {
	/// Removes the configuration provider whose handle matches.
	pub fn UnregisterDebugConfigurationProviderByHandle(
		&self,

		handle: u32,
	) -> Option<DebugConfigurationProviderRegistration> {
		let mut Keys = Vec::new();

		let _ = self.DebugConfigurationProviders.scan::<String, ()>(
			..,
			|DebugType, Provider| {
				if Provider.Body.ProviderHandle == handle {
					Keys.push(DebugType.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		let mut Removed = None;

		for Key in Keys {
			Removed = self.DebugConfigurationProviders.remove(&Key);

			if let Some(mut Providers) = self
				.DebugConfigurationProviderLists
				.read(&Key, |_, Providers| Providers.clone())
			{
				Providers
					.retain(|Provider| Provider.Body.ProviderHandle != handle);

				if Providers.is_empty() {
					let _ = self.DebugConfigurationProviderLists.remove(&Key);
				} else {
					let _ = self
						.DebugConfigurationProviderLists
						.insert(Key.clone(), Providers);
				}
			}
		}

		let _ = self
			.Registrations
			.Release_Debug(&format!("configuration:{handle}"));

		Removed
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {
	/// Removes the configuration provider whose handle matches.
	pub async fn UnregisterDebugConfigurationProviderByHandle(
		&self,

		handle: u32,
	) -> Option<DebugConfigurationProviderRegistration> {
		let _ = self
			.Registrations
			.Release_Debug(&format!("configuration:{handle}"));

		self.Registry.UnregisterConfigurationProviderByHandle(handle).await
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugConfigurationProviderRegistration::DebugDebugConfigurationProviderRegistration as DebugConfigurationProviderRegistration,
		DebugState::DebugDebugStateRow,
	},
	dev_log,
};
