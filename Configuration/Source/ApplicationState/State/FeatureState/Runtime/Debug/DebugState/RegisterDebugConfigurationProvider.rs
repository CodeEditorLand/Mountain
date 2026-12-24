//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::RegisterDebugConfigurationProvider: RegisterDebugConfigurationProvider

impl Struct {
	/// Registers a debug configuration provider.
	pub fn RegisterDebugConfigurationProvider(
		&self,

		debug_type:String,

		provider_handle:u32,

		sidecar_identifier:String,
	) -> Result<(), String> {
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

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration::Struct as DebugConfigurationProviderRegistration;
