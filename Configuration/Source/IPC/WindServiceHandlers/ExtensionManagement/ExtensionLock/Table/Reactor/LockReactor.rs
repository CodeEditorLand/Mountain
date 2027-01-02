//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::ExtensionLock::Table::Reactor::LockReactor: one extension's lock state machine

/// One queued lock request owned by the extension reactor.
struct Waiter {
	/// Request id supplied to `acquire`.
	RequestID: String,

	/// Window that made the request, when the proxy supplied one.
	WindowID: Option<String>,

	/// Wakes the waiting acquire handler when the lock is handed over.
	Sender: oneshot::Sender<Grant>,
}

/// Sole owner of one extension id's lock state.
pub struct LockReactor {
	/// Extension id this actor owns.
	ExtensionID: String,

	/// Request currently holding the lock, if any.
	Held: Option<String>,

	/// Window that currently holds the lock, when known.
	HeldWindow: Option<String>,

	/// Requests waiting for the lock, in arrival order.
	Waiters: VecDeque<Waiter>,
}

impl LockReactor {
	/// Creates an idle lock reactor for `ExtensionID`.
	pub fn New(ExtensionID: String) -> Self {
		Self {
			ExtensionID,

			Held: None,

			HeldWindow: None,

			Waiters: VecDeque::new(),
		}
	}

	/// Applies one command. Kept separate from `handle` so the state machine
	/// can be tested synchronously without a Tokio runtime.
	pub(crate) fn Apply(&mut self, Command: Command) {
		match Command {
			Command::Acquire { window, request, extension, reply } => {
				debug_assert_eq!(extension, self.ExtensionID);

				if self.Held.is_none() {
					self.Held = Some(request);

					self.HeldWindow = window;

					if reply.send(Grant::Granted).is_err() {
						// The acquire future was cancelled before it observed
						// the grant: free the lock immediately and hand it to
						// any waiter, matching the default handler's cleanup.
						self.Held = None;

						self.HeldWindow = None;

						self.GrantNext();
					}

					return;
				}

				self.Waiters.push_back(Waiter {
					RequestID: request,
					WindowID: window,
					Sender: reply,
				});
			},

			Command::Release { request, reply } => {
				self.Waiters.retain(|Each| Each.RequestID != request);

				if self.Held.as_deref() == Some(request.as_str()) {
					self.Held = None;

					self.HeldWindow = None;

					self.GrantNext();
				}

				let _ = reply.send(());
			},

			Command::ReleaseWindow { window } => {
				self.Waiters.retain(|Each| {
					Each.WindowID.as_deref() != Some(window.as_str())
				});

				if self.HeldWindow.as_deref() == Some(window.as_str()) {
					self.Held = None;

					self.HeldWindow = None;

					self.GrantNext();
				}
			},

			Command::DropWaiterOrRelease { extension, request } => {
				debug_assert_eq!(extension, self.ExtensionID);

				self.Waiters.retain(|Each| Each.RequestID != request);

				if self.Held.as_deref() == Some(request.as_str()) {
					self.Held = None;

					self.HeldWindow = None;

					self.GrantNext();
				}
			},
		}
	}

	/// Hands a free lock to the first waiter whose receiver is still alive.
	fn GrantNext(&mut self) {
		while let Some(Waiter) = self.Waiters.pop_front() {
			match Waiter.Sender.send(Grant::Granted) {
				Ok(()) => {
					self.Held = Some(Waiter.RequestID);

					self.HeldWindow = Waiter.WindowID;

					return;
				},

				Err(_) => {
					// The waiter was cancelled before it could be woken; skip
					// it.
				},
			}
		}

		self.Held = None;

		self.HeldWindow = None;
	}
}

impl ReactorActor for LockReactor {
	type Command = Command;

	type Event = ();

	fn handle(
		&mut self,

		Command: Self::Command,

		_Out: &mut Outbox<Self::Event>,
	) {
		self.Apply(Command);
	}
}

use std::collections::VecDeque;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor as ReactorActor;
use tokio::sync::oneshot;

use super::Command::{Command, Grant};
