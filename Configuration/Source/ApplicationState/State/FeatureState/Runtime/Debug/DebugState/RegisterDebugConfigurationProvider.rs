//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterDebugConfigurationProvider: RegisterDebugConfigurationProvider

#[cfg(not(feature = "ReactorDebug"))]
impl DebugDebugStateRow {
	/// Registers a debug configuration provider.
	pub fn RegisterDebugConfigurationProvider(
		&self,

		debug_type: String,

		provider_handle: u32,

		sidecar_identifier: String,
	) -> Result<(), String> {
		if let Err(Refusal) = self.Registrations.Replace_Debug(
			&format!("configuration:{provider_handle}"),
			&sidecar_identifier,
		) {
			return Err(Refusal.Message);
		}

		let Registration = DebugConfigurationProviderRegistration::New(
			provider_handle,
			sidecar_identifier,
		);

		let _ = self
			.DebugConfigurationProviders
			.insert(debug_type.clone(), Registration.clone());

		let mut Providers = self
			.DebugConfigurationProviderLists
			.read(&debug_type, |_, Providers| Providers.clone())
			.unwrap_or_default();

		Providers
			.retain(|Provider| Provider.Body.ProviderHandle != provider_handle);

		Providers.push(Registration);

		let _ =
			self.DebugConfigurationProviderLists.insert(debug_type, Providers);

		Ok(())
	}
}

#[cfg(feature = "ReactorDebug")]
impl DebugDebugStateRow {
	/// Registers a debug configuration provider.
	pub async fn RegisterDebugConfigurationProvider(
		&self,

		debug_type: String,

		provider_handle: u32,

		sidecar_identifier: String,
	) -> Result<(), String> {
		if let Err(Refusal) = self.Registrations.Replace_Debug(
			&format!("configuration:{provider_handle}"),
			&sidecar_identifier,
		) {
			return Err(Refusal.Message);
		}

		self.Registry
			.RegisterConfigurationProvider(
				debug_type,
				provider_handle,
				sidecar_identifier,
			)
			.await;

		Ok(())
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
