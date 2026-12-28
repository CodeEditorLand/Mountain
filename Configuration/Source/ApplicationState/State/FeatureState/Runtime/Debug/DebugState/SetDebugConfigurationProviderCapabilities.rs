//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::SetDebugConfigurationProviderCapabilities: SetDebugConfigurationProviderCapabilities

#[cfg(not(feature = "ReactorDebug"))]
impl Struct {

	/// Updates the provider capability flags recorded at registration time.
	pub fn SetDebugConfigurationProviderCapabilities(
		&self,

		debug_type:&str,

		has_provide:bool,

		has_resolve:bool,

		has_resolve2:bool,
	) -> Result<(), String> {
		let mut Registration = self
			.DebugConfigurationProviders
			.read(debug_type, |_, Provider| Provider.clone())
			.ok_or_else(|| {
				format!(
					"debug configuration provider not registered for type \
					 '{}'",
					debug_type
				)
			})?;

		Registration.HasProvideMethod = has_provide;

		Registration.HasResolveMethod = has_resolve;

		Registration.HasResolve2Method = has_resolve2;

		let ProviderHandle = Registration.ProviderHandle;

		let _ = self
			.DebugConfigurationProviders
			.insert(debug_type.to_string(), Registration);

		if let Some(mut Providers) = self
			.DebugConfigurationProviderLists
			.read(debug_type, |_, Providers| Providers.clone())

		{
			let mut Updated = false;

			for Provider in &mut Providers {
				if Provider.ProviderHandle == ProviderHandle {
					Provider.HasProvideMethod = has_provide;

					Provider.HasResolveMethod = has_resolve;

					Provider.HasResolve2Method = has_resolve2;

					Updated = true;
				}
			}

			if !Updated {
				if let Some(Last) = Providers.last_mut() {
					Last.HasProvideMethod = has_provide;

					Last.HasResolveMethod = has_resolve;

					Last.HasResolve2Method = has_resolve2;
				}
			}

			let _ = self
				.DebugConfigurationProviderLists
				.insert(debug_type.to_string(), Providers);
		}

		Ok(())
	}
}

#[cfg(feature = "ReactorDebug")]
impl Struct {

	/// Updates the provider capability flags recorded at registration time.
	pub async fn SetDebugConfigurationProviderCapabilities(
		&self,

		debug_type:&str,

		has_provide:bool,

		has_resolve:bool,

		has_resolve2:bool,
	) -> Result<(), String> {
		self.Registry
			.SetConfigurationProviderCapabilities(
				debug_type,

				has_provide,

				has_resolve,

				has_resolve2,
			)
			.await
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
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct,
	dev_log,
};
