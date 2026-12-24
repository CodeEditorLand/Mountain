//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::ImplDefault: ImplDefault

impl Default for Struct {
	fn default() -> Self {
		dev_log!("exthost", "[DebugState] Initializing default debug state...");

		Self {
			ActiveDebugSessionID:Arc::new(Mutex::new(None)),

			ActiveStackItem:Arc::new(Mutex::new(None)),

			Breakpoints:Arc::new(BBTreeMap::new()),

			DebugAdapterDescriptorFactories:Arc::new(BBTreeMap::new()),

			DebugAdapterHandles:Arc::new(BBTreeMap::new()),

			DebugConfigurationProviders:Arc::new(BBTreeMap::new()),

			DebugConfigurationProviderLists:Arc::new(BBTreeMap::new()),

			DebugConsoles:Arc::new(BBTreeMap::new()),

			DebugSessions:Arc::new(BBTreeMap::new()),

			NextDapSeq:Arc::new(AtomicU64::new(1)),

			PendingDapRequests:Arc::new(Mutex::new(HashMap::new())),

			ProvidedConfigurations:Arc::new(BBTreeMap::new()),

			ResolvedConfigurations:Arc::new(BBTreeMap::new()),
		}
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
