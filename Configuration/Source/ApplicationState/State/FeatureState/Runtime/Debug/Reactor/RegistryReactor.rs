//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryReactor: RegistryReactor

/// Typed reactor that solely owns the debug configuration provider
/// registrations, adapter descriptor factory registrations and configuration
/// caches.
///
/// Every mutation updates the actor's maps and publishes a new immutable
/// `Arc<RegistrySnapshot>` before replying, so readers observe whole-value
/// snapshots without a mutex.
pub struct RegistryReactor {
	/// Latest debug configuration provider per debug type.
	DebugConfigurationProviders:
		BBTreeMap<String, DebugConfigurationProviderRegistration>,

	/// Ordered configuration provider lists per debug type.
	DebugConfigurationProviderLists:
		BBTreeMap<String, Vec<DebugConfigurationProviderRegistration>>,

	/// Debug adapter descriptor factories keyed by debug type.
	DebugAdapterDescriptorFactories:
		BBTreeMap<String, DebugAdapterDescriptorFactoryRegistration>,

	/// Provided configuration caches keyed by debug type.
	ProvidedConfigurations: BBTreeMap<String, Value>,

	/// Resolved configuration caches keyed by debug type.
	ResolvedConfigurations: BBTreeMap<String, Value>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<RegistrySnapshot>>,
}

impl RegistryReactor {
	/// Creates a reactor owning the state in `Initial` and publishing
	/// snapshots to `Snapshot`.
	pub fn new(
		Initial: Arc<RegistrySnapshot>,

		Snapshot: Latest<Arc<RegistrySnapshot>>,
	) -> Self {
		Self {
			DebugConfigurationProviders: Initial
				.DebugConfigurationProviders
				.clone(),

			DebugConfigurationProviderLists: Initial
				.DebugConfigurationProviderLists
				.clone(),

			DebugAdapterDescriptorFactories: Initial
				.DebugAdapterDescriptorFactories
				.clone(),

			ProvidedConfigurations: Initial.ProvidedConfigurations.clone(),

			ResolvedConfigurations: Initial.ResolvedConfigurations.clone(),

			Snapshot,
		}
	}

	/// Publishes a new immutable snapshot of the actor's state.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(RegistrySnapshot {
			DebugConfigurationProviders: self
				.DebugConfigurationProviders
				.clone(),

			DebugConfigurationProviderLists: self
				.DebugConfigurationProviderLists
				.clone(),

			DebugAdapterDescriptorFactories: self
				.DebugAdapterDescriptorFactories
				.clone(),

			ProvidedConfigurations: self.ProvidedConfigurations.clone(),

			ResolvedConfigurations: self.ResolvedConfigurations.clone(),
		}));
	}
}

impl Reactor for RegistryReactor {
	type Command = RegistryCommand;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			RegistryCommand::RegisterProvider {
				debug_type,

				provider_handle,

				sidecar_identifier,

				reply,
			} => {
				let Registration = DebugConfigurationProviderRegistration::New(
					provider_handle,
					sidecar_identifier,
				);

				self.DebugConfigurationProviders
					.insert(debug_type.clone(), Registration.clone());

				let mut Providers = self
					.DebugConfigurationProviderLists
					.get(&debug_type)
					.cloned()
					.unwrap_or_default();

				Providers.retain(|Provider| {
					Provider.Body.ProviderHandle != provider_handle
				});

				Providers.push(Registration);

				self.DebugConfigurationProviderLists
					.insert(debug_type, Providers);

				self.Publish();

				let _ = reply.send(());
			},

			RegistryCommand::SetProviderCapabilities {
				debug_type,

				has_provide,

				has_resolve,

				has_resolve2,

				reply,
			} => {
				let Some(mut Registration) =
					self.DebugConfigurationProviders.get(&debug_type).cloned()
				else {
					let _ = reply.send(Err(format!(
						"debug configuration provider not registered for \
						 type '{}'",
						debug_type
					)));

					return;
				};

				Registration.Body.HasProvideMethod = has_provide;

				Registration.Body.HasResolveMethod = has_resolve;

				Registration.Body.HasResolve2Method = has_resolve2;

				let ProviderHandle = Registration.Body.ProviderHandle;

				self.DebugConfigurationProviders
					.insert(debug_type.clone(), Registration);

				if let Some(mut Providers) = self
					.DebugConfigurationProviderLists
					.get(&debug_type)
					.cloned()
				{
					let mut Updated = false;

					for Provider in &mut Providers {
						if Provider.Body.ProviderHandle == ProviderHandle {
							Provider.Body.HasProvideMethod = has_provide;

							Provider.Body.HasResolveMethod = has_resolve;

							Provider.Body.HasResolve2Method = has_resolve2;

							Updated = true;
						}
					}

					if !Updated {
						if let Some(Last) = Providers.last_mut() {
							Last.Body.HasProvideMethod = has_provide;

							Last.Body.HasResolveMethod = has_resolve;

							Last.Body.HasResolve2Method = has_resolve2;
						}
					}

					self.DebugConfigurationProviderLists
						.insert(debug_type, Providers);
				}

				self.Publish();

				let _ = reply.send(Ok(()));
			},

			RegistryCommand::UnregisterProviderByHandle { handle, reply } => {
				let mut Keys = Vec::new();

				for (DebugType, Provider) in &self.DebugConfigurationProviders {
					if Provider.Body.ProviderHandle == handle {
						Keys.push(DebugType.clone());
					}
				}

				let mut Removed = None;

				for Key in Keys {
					Removed = self.DebugConfigurationProviders.remove(&Key);

					if let Some(mut Providers) =
						self.DebugConfigurationProviderLists.get(&Key).cloned()
					{
						Providers.retain(|Provider| {
							Provider.Body.ProviderHandle != handle
						});

						if Providers.is_empty() {
							self.DebugConfigurationProviderLists.remove(&Key);
						} else {
							self.DebugConfigurationProviderLists
								.insert(Key.clone(), Providers);
						}
					}
				}

				self.Publish();

				let _ = reply.send(Removed);
			},

			RegistryCommand::RegisterFactory {
				debug_type,

				factory_handle,

				sidecar_identifier,

				reply,
			} => {
				self.DebugAdapterDescriptorFactories.insert(
					debug_type,
					DebugAdapterDescriptorFactoryRegistration::New(
						factory_handle,
						sidecar_identifier,
					),
				);

				self.Publish();

				let _ = reply.send(());
			},

			RegistryCommand::UnregisterFactoryByHandle { handle, reply } => {
				let mut Keys = Vec::new();

				for (DebugType, Factory) in
					&self.DebugAdapterDescriptorFactories
				{
					if Factory.Body.FactoryHandle == handle {
						Keys.push(DebugType.clone());
					}
				}

				let mut Removed = None;

				for Key in Keys {
					Removed = self.DebugAdapterDescriptorFactories.remove(&Key);
				}

				self.Publish();

				let _ = reply.send(Removed);
			},

			RegistryCommand::SetProvided {
				debug_type,

				configurations,

				reply,
			} => {
				self.ProvidedConfigurations
					.insert(debug_type, Value::Array(configurations));

				self.Publish();

				let _ = reply.send(());
			},

			RegistryCommand::SetResolved {
				debug_type,

				configuration,

				reply,
			} => {
				self.ResolvedConfigurations.insert(debug_type, configuration);

				self.Publish();

				let _ = reply.send(());
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use serde_json::Value;
use bbtree::unsync::BBTreeMap;

use super::{
	RegistryCommand::RegistryCommand,
	RegistrySnapshot::RegistrySnapshot,
};
use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	DebugAdapterDescriptorFactoryRegistration::DebugDebugAdapterDescriptorFactoryRegistration as DebugAdapterDescriptorFactoryRegistration,
	DebugConfigurationProviderRegistration::DebugDebugConfigurationProviderRegistration as DebugConfigurationProviderRegistration,
};
