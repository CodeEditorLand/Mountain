//! # LibraryMountain::ApplicationState::State::ExtensionState::ExtensionRegistry::Reactor::CommandRegistryReactor: CommandRegistryReactor

/// Typed reactor that solely owns the command map.
///
/// `CommandHandler<Wry>` is `Clone`, so instead of mutating a shared map in
/// place every write builds a fresh `BBTreeMap` from the current entries and
/// publishes it as an immutable `Arc` snapshot before replying. Readers borrow
/// that snapshot and never observe a mutation in progress.
pub struct CommandRegistryReactor {
	/// The command map owned by this actor.
	Commands: Arc<BBTreeMap<String, CommandHandler<Wry>>>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<BBTreeMap<String, CommandHandler<Wry>>>>,
}

impl CommandRegistryReactor {
	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial: Arc<BBTreeMap<String, CommandHandler<Wry>>>,

		Snapshot: Latest<Arc<BBTreeMap<String, CommandHandler<Wry>>>>,
	) -> Self {
		Self { Commands: Initial, Snapshot }
	}

	/// Copies the current command entries into a fresh map so the next write
	/// can publish an immutable snapshot without mutating readers' map.
	fn CopyOf(
		Commands: &BBTreeMap<String, CommandHandler<Wry>>,
	) -> BBTreeMap<String, CommandHandler<Wry>> {
		let mut Copy = BBTreeMap::new();

		let _ = Commands.scan::<String, ()>(.., |Key, Handler| {
			let _ = Copy.insert(Key.clone(), Handler.clone());

			ControlFlow::Continue(())
		});

		Copy
	}
}

impl Reactor for CommandRegistryReactor {
	type Command = CommandRegistryCommand;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			CommandRegistryCommand::RegisterCommand {
				name,

				handler,

				reply,
			} => {
				let mut Next = Self::CopyOf(&self.Commands);

				let _ = Next.insert(name, handler);

				self.Commands = Arc::new(Next);

				// Publish the immutable snapshot before acknowledging so a
				// writer that awaits the reply can immediately observe it.
				self.Snapshot.publish(Arc::clone(&self.Commands));

				let _ = reply.send(());
			},

			CommandRegistryCommand::UnregisterCommand { name, reply } => {
				let mut Next = Self::CopyOf(&self.Commands);

				let _ = Next.remove(&name);

				self.Commands = Arc::new(Next);

				self.Snapshot.publish(Arc::clone(&self.Commands));

				let _ = reply.send(());
			},
		}
	}
}

use std::{ops::ControlFlow, sync::Arc};

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use bbtree::BBTreeMap;
use tauri::Wry;

use super::CommandRegistryCommand::CommandRegistryCommand;
use crate::Environment::CommandProvider::Types::CommandHandler::TypesCommandHandler as CommandHandler;
