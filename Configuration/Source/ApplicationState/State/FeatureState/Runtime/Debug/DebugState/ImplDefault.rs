//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::DebugState::ImplDefault: ImplDefault

#[cfg(not(feature = "ReactorDebug"))]
impl Default for DebugDebugStateRow {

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

			NextDAPSeq:Arc::new(AtomicU64::new(1)),

			PendingDAPRequests:Arc::new(Mutex::new(LocalBBTreeMap::new())),

			ProvidedConfigurations:Arc::new(BBTreeMap::new()),

			ResolvedConfigurations:Arc::new(BBTreeMap::new()),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

/// `ReactorDebug` mode: the state gets three handles with empty snapshots.
/// No task is spawned here, so `default()` stays valid outside a Tokio
/// runtime; each actor starts lazily on its first async write.
#[cfg(feature = "ReactorDebug")]
impl Default for DebugDebugStateRow {

	fn default() -> Self {
		dev_log!("exthost", "[DebugState] Initializing default debug state...");

		Self {
			Sessions:super::super::Reactor::SessionHandle::Handle::new(),

			Registry:super::super::Reactor::RegistryHandle::Handle::new(),

			Pending:super::super::Reactor::PendingHandle::Handle::new(),

			Registrations:Common::Generated::ProviderRegistration::Provider_Registration::New(),
		}
	}
}

use std::sync::{
	Arc,
	atomic::{AtomicU64, Ordering},
};

use bbtree::{BBTreeMap, unsync::BBTreeMap as LocalBBTreeMap};

use parking_lot::Mutex;

use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::DebugState::DebugDebugStateRow,
	dev_log,
};
