//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterDebugConfigurationProvider: RegisterDebugConfigurationProvider

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Registers a debug configuration provider.
	pub fn RegisterDebugConfigurationProvider(
		&self,

		debug_type:String,

		provider_handle:u32,

		sidecar_identifier:String,
	) -> Result<(), String> {
		if let Err(Refusal) = self.Registrations.Replace_Debug(
			&format!("configuration:{provider_handle}"),

			&sidecar_identifier,
		) {
			return Err(Refusal.Message);
		}

		let Registration = DebugConfigurationProviderRegistration {
			HasProvideMethod:false,

			HasResolve2Method:false,

			HasResolveMethod:false,

			ProviderHandle:provider_handle,

			SideCarIdentifier:sidecar_identifier,
		};

		let _ = self
			.DebugConfigurationProviders
			.insert(debug_type.clone(), Registration.clone());

		let mut Providers = self
			.DebugConfigurationProviderLists
			.read(&debug_type, |_, Providers| Providers.clone())
			.unwrap_or_default();

		Providers.retain(|Provider| Provider.ProviderHandle != provider_handle);

		Providers.push(Registration);

		let _ =
			self.DebugConfigurationProviderLists.insert(debug_type, Providers);

		Ok(())
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Registers a debug configuration provider.
	pub async fn RegisterDebugConfigurationProvider(
		&self,

		debug_type:String,

		provider_handle:u32,

		sidecar_identifier:String,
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

use std::{
	collections::HashMap,
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
};

use bbtree::BBTreeMap;

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugConfigurationProviderRegistration::Struct as DebugConfigurationProviderRegistration,
		DebugState::Struct,
	},
	dev_log,
};
