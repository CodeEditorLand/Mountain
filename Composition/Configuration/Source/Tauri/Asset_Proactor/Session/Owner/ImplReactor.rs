//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::ImplReactor: Reactor trait implementation

impl ReactorTrait for super::Struct {
	type Command = Command;

	type Event = Event;

	fn handle(&mut self, Message: Command, out: &mut Outbox<Event>) {
		match Message {
			Command::Plan { Base, Reply } => {
				self.Plan_Command(Base, Reply, out);
			},

			Command::Start { Base, Mode, Reply } => {
				self.Admit(Base, Mode, Start_Reply::Wait(Reply), out);
			},

			Command::Submit { Base, Mode, Reply } => {
				self.Admit(Base, Mode, Start_Reply::Detached(Reply), out);
			},

			Command::Cancel { Job, Reply } => {
				self.Cancel_Job(Job, Reply, out);
			},

			Command::Invalidate { Reply } => {
				self.Generation += 1;

				let Superseded = self.Supersede(
					"asset job superseded by invalidation",
					Record_Kind::Invalidated,
					out,
				);

				out.push(Event::Invalidated {
					Generation: self.Generation,

					Superseded_Jobs: Superseded,
				});

				self.Publish();

				let _ = Reply.send(self.Generation);
			},

			Command::Completed(Completion { key: Op, outcome: Outcome }) => {
				self.On_Completed(Op, Outcome, out);
			},

			Command::Shutdown => {
				if self.Closed {
					return;
				}

				self.Closed = true;

				self.Generation += 1;

				let Cancelled = self.Supersede(
					"asset proactor is shutting down",
					Record_Kind::Invalidated,
					out,
				);

				// Drop the runtime handle and the forwarding proactor so the
				// completion mailbox closes and the forward task ends.
				self.Operations.take();

				if let Some(Task) = self.Forward_Task.take() {
					Task.abort();
				}

				// Release the stored self-handle clone; the last external
				// handle already dropped before sending Shutdown.
				let Own = Slot_Lock(&self.Actor_Slot).take();

				drop(Own);

				out.push(Event::Shutdown { Cancelled_Jobs: Cancelled });

				self.Publish();
			},
		}
	}
}

use ::Reactor::{
	Actor::{
		Outbox,
		Reactor as ReactorTrait,
	},
	Completion,
};

use crate::Tauri::Asset_Proactor::Protocol::{
	Command::Enum as Command,
	Event::Enum as Event,
};
use crate::Tauri::Asset_Proactor::Session::{
	Slot_Lock::Fn as Slot_Lock,
	Start_Reply::Enum as Start_Reply,
};
use crate::Tauri::Asset_Proactor::Vocabulary::Record_Kind::Enum as Record_Kind;
