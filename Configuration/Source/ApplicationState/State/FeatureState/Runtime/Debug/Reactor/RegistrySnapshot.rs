//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistrySnapshot: RegistrySnapshot

use std::collections::BTreeMap;

use serde_json::Value;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	DebugAdapterDescriptorFactoryRegistration::Struct as DebugAdapterDescriptorFactoryRegistration,
	DebugConfigurationProviderRegistration::Struct as DebugConfigurationProviderRegistration,
};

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
		BTreeMap<String, DebugConfigurationProviderRegistration>,

	/// Every configuration provider registered per debug type, in
	/// registration order.
	pub DebugConfigurationProviderLists:
		BTreeMap<String, Vec<DebugConfigurationProviderRegistration>>,

	/// Debug adapter descriptor factories keyed by debug type.
	pub DebugAdapterDescriptorFactories:
		BTreeMap<String, DebugAdapterDescriptorFactoryRegistration>,

	/// Last configurations provided per debug type (stored as JSON arrays).
	pub ProvidedConfigurations:BTreeMap<String, Value>,

	/// Last resolved configuration per debug type.
	pub ResolvedConfigurations:BTreeMap<String, Value>,
}
