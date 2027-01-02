//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistrySnapshot: RegistrySnapshot

/// Immutable snapshot of the debug provider, adapter-factory and
/// configuration-cache state.
///
/// Published by `RegistryReactor` after every applied command. Readers borrow
/// it synchronously through `RegistryHandle::Read` /
/// `RegistryHandle::Snapshot`.
#[derive(Clone)]
pub struct RegistrySnapshot {
	/// Latest debug configuration provider per debug type.
	pub DebugConfigurationProviders:
		BBTreeMap<String, DebugConfigurationProviderRegistration>,

	/// Every configuration provider registered per debug type, in
	/// registration order.
	pub DebugConfigurationProviderLists:
		BBTreeMap<String, Vec<DebugConfigurationProviderRegistration>>,

	/// Debug adapter descriptor factories keyed by debug type.
	pub DebugAdapterDescriptorFactories:
		BBTreeMap<String, DebugAdapterDescriptorFactoryRegistration>,

	/// Last configurations provided per debug type (stored as JSON arrays).
	pub ProvidedConfigurations: BBTreeMap<String, Value>,

	/// Last resolved configuration per debug type.
	pub ResolvedConfigurations: BBTreeMap<String, Value>,
}

use serde_json::Value;
use bbtree::unsync::BBTreeMap;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	DebugAdapterDescriptorFactoryRegistration::DebugDebugAdapterDescriptorFactoryRegistration as DebugAdapterDescriptorFactoryRegistration,
	DebugConfigurationProviderRegistration::DebugDebugConfigurationProviderRegistration as DebugConfigurationProviderRegistration,
};
