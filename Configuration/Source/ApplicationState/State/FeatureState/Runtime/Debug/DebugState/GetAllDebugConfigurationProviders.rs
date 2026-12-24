//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::GetAllDebugConfigurationProviders: GetAllDebugConfigurationProviders

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use bbtree::BBTreeMap;
use parking_lot::Mutex;
use crate::dev_log;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::Struct;
use crate::ApplicationState::State::FeatureState::Runtime::Debug::DebugConfigurationProviderRegistration::Struct as DebugConfigurationProviderRegistration;

impl Struct {
	/// Gets all registered debug configuration providers.
	pub fn GetAllDebugConfigurationProviders(
		&self,
	) -> HashMap<String, DebugConfigurationProviderRegistration> {
		self.DebugConfigurationProviders.range_cloned::<String, _>(..).collect()
	}
}
