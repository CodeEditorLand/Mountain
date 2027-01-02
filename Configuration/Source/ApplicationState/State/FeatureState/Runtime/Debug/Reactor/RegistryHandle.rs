//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::RegistryHandle: Handle

/// Bounded capacity of the registry actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the debug provider/configuration registry
/// reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// The provider maps are never behind a blocking mutex: the actor owns them
/// once started and readers borrow the latest immutable
/// `Arc<RegistrySnapshot>` snapshot.
#[derive(Clone)]
pub struct Handle {
	/// Latest immutable snapshot of the registry state.
	Snapshot: Latest<Arc<RegistrySnapshot>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<RegistryCommand>>>,
}

impl Handle {
	/// Creates a handle whose snapshot is empty.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from `DebugState::default()` in synchronous tests). The
	/// actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(RegistrySnapshot {
				DebugConfigurationProviders: BBTreeMap::new(),

				DebugConfigurationProviderLists: BBTreeMap::new(),

				DebugAdapterDescriptorFactories: BBTreeMap::new(),

				ProvidedConfigurations: BBTreeMap::new(),

				ResolvedConfigurations: BBTreeMap::new(),
			})),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable registry snapshot.
	///
	/// No mutex is taken and the snapshot is not cloned; the closure borrows
	/// it directly for its duration.
	pub fn Read<R>(&self, Access: impl FnOnce(&RegistrySnapshot) -> R) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &RegistrySnapshot = &*Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest registry snapshot.
	pub fn Snapshot(&self) -> Arc<RegistrySnapshot> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Registers a configuration provider and awaits the reply sent after the
	/// new snapshot is published.
	pub async fn RegisterConfigurationProvider(
		&self,

		debug_type: String,

		provider_handle: u32,

		sidecar_identifier: String,
	) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(RegistryCommand::RegisterProvider {
				debug_type,

				provider_handle,

				sidecar_identifier,

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Registry reactor is not accepting commands; \
				 register provider skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Updates provider capability flags and awaits the outcome sent after
	/// the new snapshot is published.
	pub async fn SetConfigurationProviderCapabilities(
		&self,

		debug_type: &str,

		has_provide: bool,

		has_resolve: bool,

		has_resolve2: bool,
	) -> Result<(), String> {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(RegistryCommand::SetProviderCapabilities {
				debug_type: debug_type.to_string(),

				has_provide,

				has_resolve,

				has_resolve2,

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Registry reactor is not accepting commands; \
				 set provider capabilities skipped"
			);

			return Err(format!(
				"debug configuration provider not registered for type '{}'",
				debug_type
			));
		}

		match Answer.await {
			Ok(Outcome) => Outcome,

			Err(_) => {
				Err(format!(
					"debug configuration provider not registered for type '{}'",
					debug_type
				))
			},
		}
	}

	/// Removes the configuration provider whose handle matches and awaits the
	/// removed registration, or `None` when absent.
	pub async fn UnregisterConfigurationProviderByHandle(
		&self,

		handle: u32,
	) -> Option<DebugConfigurationProviderRegistration> {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(RegistryCommand::UnregisterProviderByHandle {
				handle,

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Registry reactor is not accepting commands; \
				 unregister provider skipped"
			);

			return None;
		}

		Answer.await.ok().flatten()
	}

	/// Registers an adapter descriptor factory and awaits the reply sent
	/// after the new snapshot is published.
	pub async fn RegisterAdapterDescriptorFactory(
		&self,

		debug_type: String,

		factory_handle: u32,

		sidecar_identifier: String,
	) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(RegistryCommand::RegisterFactory {
				debug_type,

				factory_handle,

				sidecar_identifier,

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Registry reactor is not accepting commands; \
				 register factory skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Removes the adapter descriptor factory whose handle matches and awaits
	/// the removed registration, or `None` when absent.
	pub async fn UnregisterAdapterDescriptorFactoryByHandle(
		&self,

		handle: u32,
	) -> Option<DebugAdapterDescriptorFactoryRegistration> {
		let Actor = self.Actor().await;

		let (Reply, Answer) = oneshot::channel();

		if Actor
			.send(RegistryCommand::UnregisterFactoryByHandle {
				handle,

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Registry reactor is not accepting commands; \
				 unregister factory skipped"
			);

			return None;
		}

		Answer.await.ok().flatten()
	}

	/// Caches the provided configurations for `debug_type` and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn SetProvidedConfigurations(
		&self,

		debug_type: &str,

		configurations: Vec<Value>,
	) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(RegistryCommand::SetProvided {
				debug_type: debug_type.to_string(),

				configurations,

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Registry reactor is not accepting commands; \
				 set provided configurations skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Caches the resolved configuration for `debug_type` and awaits the
	/// reply sent after the new snapshot is published.
	pub async fn SetResolvedConfiguration(
		&self,

		debug_type: &str,

		configuration: Value,
	) {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor
			.send(RegistryCommand::SetResolved {
				debug_type: debug_type.to_string(),

				configuration,

				reply: Reply,
			})
			.await
			.is_err()
		{
			dev_log!(
				"debug",
				"warn: [DebugState] Registry reactor is not accepting commands; \
				 set resolved configuration skipped"
			);

			return;
		}

		let _ = Applied.await;
	}

	/// Returns the actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<RegistryCommand> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						RegistryReactor::new(Initial, self.Snapshot.clone()),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}
}

use std::sync::Arc;

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use serde_json::Value;
use bbtree::unsync::BBTreeMap;
use tokio::sync::{OnceCell, oneshot};

use super::{
	RegistryCommand::RegistryCommand,
	RegistryReactor::RegistryReactor,
	RegistrySnapshot::RegistrySnapshot,
};
use crate::{
	ApplicationState::State::FeatureState::Runtime::Debug::{
		DebugAdapterDescriptorFactoryRegistration::DebugDebugAdapterDescriptorFactoryRegistration as DebugAdapterDescriptorFactoryRegistration,
		DebugConfigurationProviderRegistration::DebugDebugConfigurationProviderRegistration as DebugConfigurationProviderRegistration,
	},
	dev_log,
};
