//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::SessionReactor: SessionReactor

/// Typed reactor that solely owns the debug session, breakpoint, focus,
/// adapter-handle and console state.
///
/// Every mutation updates the actor's maps and publishes a new immutable
/// `Arc<SessionSnapshot>` before replying, so readers observe whole-value
/// snapshots without a mutex.
pub struct SessionReactor {
	/// Active debug sessions indexed by session id.
	DebugSessions: BBTreeMap<String, DebugSessionEntry>,

	/// Ext-host debug adapter handles keyed by session id.
	DebugAdapterHandles: BBTreeMap<String, u32>,

	/// Breakpoints keyed by breakpoint id.
	Breakpoints: BBTreeMap<String, BreakpointEntry>,

	/// Focused debug session id.
	ActiveDebugSessionID: Option<String>,

	/// Focused stack item.
	ActiveStackItem: Option<Value>,

	/// Per-session debug console snapshots keyed by session id.
	DebugConsoles: BBTreeMap<String, Value>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<SessionSnapshot>>,
}

impl SessionReactor {
	/// Creates a reactor owning the state in `Initial` and publishing
	/// snapshots to `Snapshot`.
	pub fn new(
		Initial: Arc<SessionSnapshot>,

		Snapshot: Latest<Arc<SessionSnapshot>>,
	) -> Self {
		Self {
			DebugSessions: Initial.DebugSessions.clone(),

			DebugAdapterHandles: Initial.DebugAdapterHandles.clone(),

			Breakpoints: Initial.Breakpoints.clone(),

			ActiveDebugSessionID: Initial.ActiveDebugSessionID.clone(),

			ActiveStackItem: Initial.ActiveStackItem.clone(),

			DebugConsoles: Initial.DebugConsoles.clone(),

			Snapshot,
		}
	}

	/// Publishes a new immutable snapshot of the actor's state.
	fn Publish(&self) {
		self.Snapshot.publish(Arc::new(SessionSnapshot {
			DebugSessions: self.DebugSessions.clone(),

			DebugAdapterHandles: self.DebugAdapterHandles.clone(),

			Breakpoints: self.Breakpoints.clone(),

			ActiveDebugSessionID: self.ActiveDebugSessionID.clone(),

			ActiveStackItem: self.ActiveStackItem.clone(),

			DebugConsoles: self.DebugConsoles.clone(),
		}));
	}
}

impl Reactor for SessionReactor {
	type Command = SessionCommand;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			SessionCommand::RegisterSession { entry, reply } => {
				let SessionID = entry.Body.SessionID.clone();

				self.DebugSessions.insert(SessionID.clone(), entry);

				self.ActiveDebugSessionID = Some(SessionID);

				self.ActiveStackItem = None;

				self.Publish();

				let _ = reply.send(());
			},

			SessionCommand::UnregisterSession { session_id, reply } => {
				let Removed = self.DebugSessions.remove(&session_id);

				if Removed.is_some() {
					// Drop the closed session's console buffer with the
					// session.
					let _ = self.DebugConsoles.remove(&session_id);

					if self.ActiveDebugSessionID.as_deref()
						== Some(session_id.as_str())
					{
						self.ActiveDebugSessionID = None;

						let mut Remaining: Vec<String> =
							self.DebugSessions.keys().cloned().collect();

						Remaining.sort();

						if let Some(Next) = Remaining.first() {
							self.ActiveDebugSessionID = Some(Next.clone());
						}
					}

					let StackOwnedBySession = self
						.ActiveStackItem
						.as_ref()
						.and_then(|Item| Item.get("sessionId"))
						.and_then(Value::as_str)
						.map(str::to_string)
						.as_deref()
						== Some(session_id.as_str());

					if StackOwnedBySession {
						self.ActiveStackItem = None;
					}
				}

				self.Publish();

				let _ = reply.send(Removed);
			},

			SessionCommand::RegisterAdapterHandle {
				session_id,

				handle,

				reply,
			} => {
				self.DebugAdapterHandles.insert(session_id, handle);

				self.Publish();

				let _ = reply.send(());
			},

			SessionCommand::UnregisterAdapterHandle { session_id, reply } => {
				let Removed = self.DebugAdapterHandles.remove(&session_id);

				self.Publish();

				let _ = reply.send(Removed);
			},

			SessionCommand::AddBreakpoints { entries, reply } => {
				for Entry in entries {
					self.Breakpoints.insert(Entry.id.clone(), Entry);
				}

				self.Publish();

				let _ = reply.send(());
			},

			SessionCommand::RemoveBreakpoints { ids, reply } => {
				for ID in ids {
					self.Breakpoints.remove(ID.as_str());
				}

				self.Publish();

				let _ = reply.send(());
			},

			SessionCommand::SetActiveSession { session_id, reply } => {
				self.ActiveDebugSessionID = session_id;

				self.Publish();

				let _ = reply.send(());
			},

			SessionCommand::ClearActiveSession { session_id, reply } => {
				if self.ActiveDebugSessionID.as_deref()
					== Some(session_id.as_str())
				{
					self.ActiveDebugSessionID = None;
				}

				let Remaining = self.ActiveDebugSessionID.clone();

				self.Publish();

				let _ = reply.send(Remaining);
			},

			SessionCommand::SetActiveStackItem { item, reply } => {
				self.ActiveStackItem = item;

				self.Publish();

				let _ = reply.send(());
			},

			SessionCommand::AppendConsole {
				session_id,

				category,

				output,

				reply,
			} => {
				let Key = session_id.clone();

				let mut Lines: Vec<Value> = self
					.DebugConsoles
					.get(&Key)
					.and_then(|Entry| Entry.get("lines"))
					.and_then(Value::as_array)
					.cloned()
					.unwrap_or_default();

				Lines.push(json!({
					"category": category,
					"output": output,
				}));

				// Bound the per-session buffer: evict the oldest lines beyond
				// the retention cap after every append.
				let Max =
					super::super::DebugState::MaxRetainedConsoleLines::Value;

				if Lines.len() > Max {
					let Excess = Lines.len() - Max;

					Lines.drain(0..Excess);
				}

				let Snapshot = json!({
					"lines": Lines,
					"sessionId": session_id,
				});

				self.DebugConsoles.insert(Key, Snapshot.clone());

				self.Publish();

				let _ = reply.send(Snapshot);
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use serde_json::{Value, json};
use bbtree::unsync::BBTreeMap;

use super::{SessionCommand::SessionCommand, SessionSnapshot::SessionSnapshot};
use crate::ApplicationState::State::FeatureState::Runtime::Debug::{
	BreakpointEntry::DebugBreakpointEntryRowType as BreakpointEntry,
	DebugSessionEntry::DebugDebugSessionEntry as DebugSessionEntry,
};
