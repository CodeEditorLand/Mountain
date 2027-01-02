//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Dispatch::Dispatch: dispatch pending copy and stage work without blocking

impl super::super::Struct {
	/// Dispatch pending copy and stage work; never blocks.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Dispatch(
		&mut self,
		out: &mut Outbox<Event>,
	) {
		if self.Closed {
			return;
		}

		self.Dispatch_Copy(out);

		self.Dispatch_Stage(out);
	}
}

use ::Reactor::Actor::Outbox::Outbox;

use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;