//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::Router: extension-actor registry reactor

/// Bounded mailbox capacity of each extension lock reactor.
pub(crate) const ExtensionCapacity: usize = 64;

/// Bounded mailbox capacity of the router that owns the actor map.
pub(crate) const RouterCapacity: usize = 64;

/// Commands accepted by the extension-lock router.
pub(crate) enum RouterCommand {
	/// Returns the actor owning `extension`, spawning it on first use.
	Lookup {
		/// Extension id whose actor handle is requested.
		extension: String,

		/// Fulfilled with the owning actor's handle.
		reply: oneshot::Sender<ReactorHandle<LockCommand>>,
	},

	/// Returns every extension actor handle for a broadcast release.
	Handles {
		/// Fulfilled with a snapshot of every actor handle.
		reply: oneshot::Sender<Vec<ReactorHandle<LockCommand>>>,
	},

	/// Dispatches a window release to every extension actor.
	ReleaseWindow {
		/// Window id whose locks and waiters are released.
		window: String,
	},
}

/// Sole owner of the extension-id to actor-handle map.
#[derive(Default)]
pub(crate) struct RouterReactor {
	/// One lazily spawned lock reactor per extension id ever seen.
	Actors: BBTreeMap<String, ReactorHandle<LockCommand>>,
}

impl RouterReactor {
	/// Applies one router command. Kept separate from `handle` for direct
	/// synchronous testing; `Lookup` still requires a Tokio runtime because it
	/// spawns the extension actor.
	pub(crate) fn Apply(&mut self, Command: RouterCommand) {
		match Command {
			RouterCommand::Lookup { extension, reply } => {
				let Actor =
					self.Actors.entry(extension.clone()).or_insert_with(|| {
						let (Handle, _Task) = spawn(
							LockReactor::New(extension),
							ExtensionCapacity,
							|_Event: ()| {},
						);

						Handle
					});

				let _ = reply.send(Actor.clone());
			},

			RouterCommand::Handles { reply } => {
				let _ = reply.send(self.Actors.values().cloned().collect());
			},

			RouterCommand::ReleaseWindow { window } => {
				for Actor in self.Actors.values() {
					SendSync(
						Actor,
						LockCommand::ReleaseWindow { window: window.clone() },
					);
				}
			},
		}
	}
}

impl ReactorActor for RouterReactor {
	type Command = RouterCommand;

	type Event = ();

	fn handle(
		&mut self,

		Command: Self::Command,

		_Out: &mut Outbox<Self::Event>,
	) {
		self.Apply(Command);
	}
}

use bbtree::unsync::BBTreeMap;
use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor as ReactorActor;
use ::Reactor::Actor::ReactorHandle::ReactorHandle;
use ::Reactor::Actor::Spawn::spawn;
use tokio::sync::oneshot;

use super::{
	Command::Command as LockCommand,
	LockReactor::LockReactor,
	Runtime::SendSync,
};
