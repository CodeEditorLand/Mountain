//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetDebugConfigurationProviders: GetDebugConfigurationProviders

impl Struct {
	/// Gets every configuration provider registered for `debug_type`, in
	/// registration order.
	pub fn GetDebugConfigurationProviders(
		&self,

		debug_type:&str,
	) -> Vec<DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviderLists
			.read(debug_type, |_, Providers| Providers.clone())
			.unwrap_or_default()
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
