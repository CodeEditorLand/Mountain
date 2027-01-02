//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::View::Stale: record a completion for a stale or unknown operation

impl super::super::Struct {
	/// Record a completion that no live flight (or no live generation) owns.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Stale(&mut self, Op: RequestKey, out: &mut Outbox<Event>) {
		self.Counters.Stale += 1;

		self.Record_File(Record {
			Job: 0,

			Generation: self.Generation,

			Op,

			Destination: String::new(),

			Source: PathBuf::new(),

			Outcome: File_Outcome_Kind::Stale,

			Bytes: 0,

			Message: Some(String::from(
				"completion for a stale or unknown operation",
			)),
		});

		out.push(Event::Stale { Op });

		self.Publish();
	}
}

use std::path::PathBuf;

use ::Reactor::{
	Actor::Outbox,
	RequestKey,
};

use crate::Tauri::Asset_Proactor::Outcome::Record::Struct as Record;
use crate::Tauri::Asset_Proactor::Protocol::Event::Enum as Event;
use crate::Tauri::Asset_Proactor::Vocabulary::File_Outcome_Kind::Enum as File_Outcome_Kind;
