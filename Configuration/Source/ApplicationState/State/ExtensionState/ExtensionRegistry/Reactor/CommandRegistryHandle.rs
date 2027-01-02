//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryHandle: CommandRegistryHandle

use std::{
	borrow::Borrow,
	ops::{ControlFlow, RangeBounds},
	sync::Arc,
};

use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use ::Reactor::Latest::Latest;
use bbtree::BBTreeMap;
use tauri::Wry;
use tokio::sync::{OnceCell, oneshot};

use super::{
	CommandRegistryCommand::CommandRegistryCommand,
	CommandRegistryReactor::CommandRegistryReactor,
};
use crate::Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler;

/// Bounded capacity of the command registry actor's command mailbox.
pub(super) const CommandCapacity: usize = 64;

/// Cheaply cloneable handle to the extension registry's command reactor.
///
/// Clones share the latest-value snapshot and the lazily started actor handle.
/// Reads borrow the latest immutable `Arc<BBTreeMap<...>>` snapshot through
/// `With`, `scan` or `read` with no mutex; writes are typed commands sent to
/// the owning actor.
#[derive(Clone)]
pub struct CommandRegistryHandle {
	/// Latest immutable snapshot of the command map.
	Snapshot: Latest<Arc<BBTreeMap<String, CommandHandler<Wry>>>>,

	/// Handle to the lazily started actor. Shared across clones through `Arc`
	/// so concurrent first writes initialize it exactly once.
	Actor: Arc<OnceCell<ReactorHandle<CommandRegistryCommand>>>,
}

impl CommandRegistryHandle {
	/// Creates a handle whose snapshot is an empty command map.
	///
	/// Does not spawn a task, so it is safe to call outside a Tokio runtime
	/// (for example from
	/// `ExtensionRegistry::ExtensionStateExtensionRegistryRow::default()` in
	/// synchronous tests). The actor starts lazily on the first async write.
	pub fn new() -> Self {
		Self {
			Snapshot: Latest::new(Arc::new(BBTreeMap::new())),

			Actor: Arc::new(OnceCell::new()),
		}
	}

	/// Runs `Access` with the latest immutable command map snapshot.
	///
	/// No mutex is taken and the map is not cloned; the closure borrows the
	/// snapshot directly for its duration.
	pub fn With<R>(
		&self,

		Access: impl FnOnce(&BBTreeMap<String, CommandHandler<Wry>>) -> R,
	) -> R {
		let Snapshot = self.Snapshot.borrow();

		Access({
			let Eliminated: &BBTreeMap<String, CommandHandler<Wry>> =
				&**Snapshot;

			Eliminated
		})
	}

	/// Returns a cheap `Arc` clone of the latest command map snapshot.
	pub fn Snapshot(&self) -> Arc<BBTreeMap<String, CommandHandler<Wry>>> {
		let Snapshot = self.Snapshot.borrow();

		Arc::clone(&*Snapshot)
	}

	/// Runs `Visitor` on every command whose key lies in `range`, borrowing the
	/// latest immutable snapshot.
	///
	/// Mirrors `BBTreeMap::scan` so existing read-only consumers of the
	/// `CommandRegistry` field compile unchanged in both storage modes.
	pub fn scan<Q, R>(
		&self,

		range: impl RangeBounds<Q>,

		Visitor: impl FnMut(&String, &CommandHandler<Wry>) -> ControlFlow<R>,
	) -> Option<R>
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		let Snapshot = self.Snapshot.borrow();

		let Commands: &BBTreeMap<String, CommandHandler<Wry>> = &**Snapshot;

		Commands.scan::<Q, R>(range, Visitor)
	}

	/// Runs `Reader` on the command whose key equals `key`, borrowing the
	/// latest immutable snapshot.
	///
	/// Mirrors `BBTreeMap::read` so existing read-only consumers of the
	/// `CommandRegistry` field compile unchanged in both storage modes.
	pub fn read<Q, R>(
		&self,

		key: &Q,

		Reader: impl FnOnce(&String, &CommandHandler<Wry>) -> R,
	) -> Option<R>
	where
		String: Borrow<Q>,
		Q: Ord + ?Sized, {
		let Snapshot = self.Snapshot.borrow();

		let Commands: &BBTreeMap<String, CommandHandler<Wry>> = &**Snapshot;

		Commands.read(key, Reader)
	}

	/// Registers or overwrites a command through the owning actor and awaits
	/// the reply sent after the new snapshot is published.
	pub async fn RegisterCommand(
		&self,

		name: String,

		handler: CommandHandler<Wry>,
	) {
		let _ = self
			.Send(|reply| {
				CommandRegistryCommand::RegisterCommand { name, handler, reply }
			})
			.await;
	}

	/// Removes a command through the owning actor and awaits the reply sent
	/// after the new snapshot is published.
	pub async fn UnregisterCommand(&self, name: &str) {
		let name = name.to_string();

		let _ = self
			.Send(|reply| {
				CommandRegistryCommand::UnregisterCommand { name, reply }
			})
			.await;
	}

	/// Returns the command actor handle, starting the actor on first use.
	async fn Actor(&self) -> &ReactorHandle<CommandRegistryCommand> {
		self.Actor
			.get_or_init(|| {
				async {
					// The actor's initial state is this handle's snapshot at
					// start time. The task is detached: it ends when every
					// `ReactorHandle` clone is dropped and the mailbox closes.
					let Initial = self.Snapshot();

					let (Actor, _Task) = spawn(
						CommandRegistryReactor::new(
							Initial,
							self.Snapshot.clone(),
						),
						CommandCapacity,
						|_Event: ()| {},
					);

					Actor
				}
			})
			.await
	}

	/// Sends one command to the already-started (or starting) actor and waits
	/// for its reply. Returns `None` when the actor is closed or drops the
	/// reply.
	async fn Send<T>(
		&self,

		Build: impl FnOnce(oneshot::Sender<T>) -> CommandRegistryCommand,
	) -> Option<T> {
		let Actor = self.Actor().await;

		let (Reply, Applied) = oneshot::channel();

		if Actor.send(Build(Reply)).await.is_err() {
			dev_log!(
				"extensions",
				"warn: [ExtensionRegistry] Command registry reactor is not \
				 accepting commands; write skipped"
			);

			return None;
		}

		Applied.await.ok()
	}
}

use crate::dev_log;