//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryCommand: RegistryCommand

use serde_json::Value;
use tokio::sync::oneshot;

use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	DebugAdapterDescriptorFactoryRegistration::DebugDebugAdapterDescriptorFactoryRegistration as DebugAdapterDescriptorFactoryRegistration,
	DebugConfigurationProviderRegistration::DebugDebugConfigurationProviderRegistration as DebugConfigurationProviderRegistration,
};

/// Typed commands accepted by the debug provider/configuration registry
/// reactor.
pub enum RegistryCommand {
	/// Registers a debug configuration provider: replaces the latest per-type
	/// entry, removes any list entry with the same handle and appends the new
	/// registration to the per-type list.
	RegisterProvider {
		/// Debug type the provider serves.
		debug_type: String,

		/// Numeric provider handle allocated by the extension host.
		provider_handle: u32,

		/// Sidecar hosting the provider.
		sidecar_identifier: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Updates the capability flags on the latest provider for `debug_type`
	/// and on the matching list entry (or the last list entry when no handle
	/// matches). Replies `Err` when no provider is registered for the type.
	SetProviderCapabilities {
		/// Debug type whose provider capabilities change.
		debug_type: String,

		/// Whether the provider implements `provideDebugConfigurations`.
		has_provide: bool,

		/// Whether the provider implements `resolveDebugConfiguration`.
		has_resolve: bool,

		/// Whether the provider implements
		/// `resolveDebugConfigurationWithSubstitutedVariables`.
		has_resolve2: bool,

		/// Carries the registration outcome back to the caller.
		reply: oneshot::Sender<Result<(), String>>,
	},

	/// Removes the configuration provider whose numeric handle matches and
	/// replies with the last removed latest-entry registration, or `None`.
	UnregisterProviderByHandle {
		/// Provider handle to remove.
		handle: u32,

		/// Carries the removed registration back to the caller.
		reply: oneshot::Sender<Option<DebugConfigurationProviderRegistration>>,
	},

	/// Registers a debug adapter descriptor factory under `debug_type`,
	/// replacing any existing factory for that type.
	RegisterFactory {
		/// Debug type the factory serves.
		debug_type: String,

		/// Numeric factory handle allocated by the extension host.
		factory_handle: u32,

		/// Sidecar hosting the factory.
		sidecar_identifier: String,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Removes the adapter descriptor factory whose numeric handle matches
	/// and replies with the last removed registration, or `None`.
	UnregisterFactoryByHandle {
		/// Factory handle to remove.
		handle: u32,

		/// Carries the removed registration back to the caller.
		reply:
			oneshot::Sender<Option<DebugAdapterDescriptorFactoryRegistration>>,
	},

	/// Caches the configurations provided for `debug_type` as a JSON array.
	SetProvided {
		/// Debug type whose provided configurations are cached.
		debug_type: String,

		/// Configurations to store as `Value::Array`.
		configurations: Vec<Value>,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},

	/// Caches the last resolved configuration for `debug_type`.
	SetResolved {
		/// Debug type whose resolved configuration is cached.
		debug_type: String,

		/// Resolved configuration value to store.
		configuration: Value,

		/// Completes after the new snapshot has been published.
		reply: oneshot::Sender<()>,
	},
}
