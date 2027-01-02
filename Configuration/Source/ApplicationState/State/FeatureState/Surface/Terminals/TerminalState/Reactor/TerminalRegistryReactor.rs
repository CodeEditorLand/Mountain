//! # LibraryMountain::ApplicationState::State::FeatureState::Surface::Terminals::TerminalState::Reactor::TerminalRegistryReactor: TerminalRegistryReactor

/// Typed reactor that solely owns the terminal registry.
///
/// The registry starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every command mutates the owned maps and
/// publishes a new immutable snapshot through `Reactor::Latest` before
/// replying, so writers that await the reply can immediately observe it and
/// synchronous readers never block on a mutex.
pub struct TerminalRegistryReactor {
	/// Active terminals owned by this actor.
	ActiveTerminals: BBTreeMap<u64, Arc<TerminalStateDTO>>,

	/// Revived old-id to new-id map owned by this actor.
	RevivedIDMap: BBTreeMap<u64, u64>,

	/// Session-wide auto-reply rules owned by this actor.
	AutoReplies: Vec<AutoReplyRule>,

	/// Next terminal identifier counter owned by this actor.
	NextTerminalIdentifier: u64,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<Snapshot>>,
}

impl TerminalRegistryReactor {
	/// Creates a reactor owning the registry described by `Initial` and
	/// publishing snapshots to `Snapshot`.
	pub fn new(
		Initial: Arc<Snapshot>,

		Snapshot: Latest<Arc<Snapshot>>,
	) -> Self {
		Self {
			ActiveTerminals: Initial.ActiveTerminals.clone(),

			RevivedIDMap: Initial.RevivedIDMap.clone(),

			AutoReplies: Initial.AutoReplies.clone(),

			NextTerminalIdentifier: Initial.NextTerminalIdentifier,

			Snapshot,
		}
	}

	/// Publishes a fresh immutable snapshot of the owned registry.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(Snapshot {
			ActiveTerminals: self.ActiveTerminals.clone(),

			RevivedIDMap: self.RevivedIDMap.clone(),

			AutoReplies: self.AutoReplies.clone(),

			NextTerminalIdentifier: self.NextTerminalIdentifier,
		}));
	}
}

impl Reactor for TerminalRegistryReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			Command::AddOrUpdate { id, terminal, reply } => {
				let _ = self.ActiveTerminals.insert(id, Arc::new(terminal));

				self.Publish();

				let _ = reply.send(());
			},

			Command::Remove { id, reply } => {
				let Removed = self.ActiveTerminals.remove(&id);

				self.Publish();

				let _ = reply.send(Removed);
			},

			Command::Clear { reply } => {
				self.ActiveTerminals.clear();

				self.Publish();

				let _ = reply.send(());
			},

			Command::AllocateIdentifier { reply } => {
				let Identifier = self.NextTerminalIdentifier;

				self.NextTerminalIdentifier += 1;

				self.Publish();

				let _ = reply.send(Identifier);
			},

			Command::InsertRevivedID { old, new, reply } => {
				let _ = self.RevivedIDMap.insert(old, new);

				self.Publish();

				let _ = reply.send(());
			},

			Command::PopRevivedID { old, reply } => {
				let Value = self.RevivedIDMap.remove(&old);

				if Value.is_some() {
					self.Publish();
				}

				let _ = reply.send(Value);
			},

			Command::InstallAutoReply { rule, reply } => {
				let Existing = self
					.AutoReplies
					.iter()
					.position(|Current| Current.Match == rule.Match);

				match Existing {
					// A default answer never replaces a custom one.
					Some(Index)
						if self.AutoReplies[Index].UseCustomAnswer
							&& !rule.UseCustomAnswer => {},

					Some(Index) => {
						self.AutoReplies[Index] = rule;
					},

					None => {
						self.AutoReplies.push(rule);
					},
				}

				self.Publish();

				let _ = reply.send(());
			},

			Command::ClearAutoReplies { reply } => {
				self.AutoReplies.clear();

				self.Publish();

				let _ = reply.send(());
			},

			Command::UpdateTitle { id, title, reply } => {
				let Applied = match self.ActiveTerminals.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).Title = title;

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::UpdateShellType { id, shell_type, reply } => {
				let Applied = match self.ActiveTerminals.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).ShellType = shell_type;

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::UpdateCWD { id, cwd, reply } => {
				let Applied = match self.ActiveTerminals.get_mut(&id) {
					Some(Entry) => {
						Arc::make_mut(Entry).CurrentWorkingDirectory = cwd;

						true
					},

					None => false,
				};

				if Applied {
					self.Publish();
				}

				let _ = reply.send(Applied);
			},

			Command::Start { id, reply } => {
				let Outcome = match self.ActiveTerminals.get_mut(&id) {
					Some(Entry) => {
						let State = Arc::make_mut(Entry);

						let WasStarted = State.PTYStarted;

						State.PTYStarted = true;

						// `ReactorTerminal`: the replay shard owns the
						// append/start handoff; the registry only mirrors the
						// started flag for inspection.
						#[cfg(feature = "ReactorTerminal")]
						let Replay = {
							let _ = WasStarted;

							Vec::new()
						};

						// Default replay storage: take pending output when this
						// call performed the start transition, falling back to
						// the legacy replay buffer when nothing was pending.
						#[cfg(not(feature = "ReactorTerminal"))]
						let Replay = if WasStarted {
							Vec::new()
						} else {
							let Pending =
								std::mem::take(&mut State.PendingOutput);

							if Pending.is_empty() {
								crate::Environment::Runtime::TerminalProvider::Output::Fn::ForTerminal(id)
							} else {
								Pending
							}
						};

						Some(StartOutcome {
							Name: State.Name.clone(),

							PID: State.OSProcessIdentifier.unwrap_or(0),

							Replay,
						})
					},

					None => None,
				};

				if Outcome.is_some() {
					self.Publish();
				}

				let _ = reply.send(Outcome);
			},

			Command::AppendOutput { id, chunk, reply } => {
				let Outcome = match self.ActiveTerminals.get_mut(&id) {
					Some(Entry) => {
						if Entry.PTYStarted {
							Some(true)
						} else {
							let State = Arc::make_mut(Entry);

							State.PendingOutput.extend_from_slice(&chunk);

							let MaxBufferedBytes = crate::Environment::Runtime::TerminalProvider::Output::MaxBufferedBytes::Const;

							if State.PendingOutput.len() > MaxBufferedBytes {
								let DropCount = State.PendingOutput.len()
									- MaxBufferedBytes;

								State.PendingOutput.drain(..DropCount);
							}

							Some(false)
						}
					},

					None => None,
				};

				if matches!(Outcome, Some(false)) {
					self.Publish();
				}

				let _ = reply.send(Outcome);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use bbtree::unsync::BBTreeMap;

use super::{
	Command::Command,
	Snapshot::ReactorSnapshotRowType as Snapshot,
	StartOutcome::ReactorStartOutcome as StartOutcome,
};
use crate::ApplicationState::{
	DTO::Surface::TerminalStateDTO::SurfaceTerminalStateDTO as TerminalStateDTO,
	State::FeatureState::Surface::Terminals::AutoReplyRule::TerminalsAutoReplyRule as AutoReplyRule,
};
