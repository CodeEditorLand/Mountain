//! # MountainComposition::Tauri::Asset_Proactor::Session::Owner::Command::Cancel_Job: cancel one live job and ask Operations to cancel its in-flight entries

impl super::super::Struct {
	/// Cancel one live job: stop dispatching, abandon pending files and ask
	/// `Operations` to cancel every in-flight entry of the job.
	pub(in crate::Tauri::Asset_Proactor::Session::Owner) fn Cancel_Job(
		&mut self,

		Job_ID: u64,

		Reply: oneshot::Sender<bool>,

		out: &mut Outbox<Event>,
	) {
		let Some(Job) = self.Jobs.get_mut(&Job_ID) else {
			let _ = Reply.send(false);

			return;
		};

		if Job.Cancelling {
			let _ = Reply.send(false);

			return;
		}

		Job.Cancelling = true;

		if Job.First_Failure.is_none() {
			Job.First_Failure = Some((
				Record_Kind::Cancelled,
				String::from("asset job was cancelled"),
			));
		}

		let Pending = Job.Pending.len();

		Job.Pending.clear();

		Job.Abandoned += Pending;

		self.Counters.Files_Abandoned += Pending as u64;

		self.Job_Order.retain(|Each| *Each != Job_ID);

		let Keys: Vec<RequestKey> = self
			.Flights
			.iter()
			.filter(|(_, Flight)| Flight.Job() == Some(Job_ID))
			.map(|(Key, _)| *Key)
			.collect();

		if Keys.is_empty() {
			// Nothing is in flight for this job; settle it now.
			self.Finalize_Job(Job_ID, out);

			let _ = Reply.send(true);

			return;
		}

		self.Publish();

		if Hosted::Execution::Runtime::Available() {
			if let Some(Operations) = self.Operations.clone() {
				let _ = Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						for Key in Keys {
							let _ = Operations.cancel(Key).await;
						}

						let _ = Reply.send(true);
					},
				);
			} else {
				let _ = Reply.send(false);
			}
		} else {
			let _ = Reply.send(false);
		}
	}
}

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::RequestSlab::RequestKey;
use tokio::sync::oneshot;

use crate::Tauri::Asset_Proactor::{
	Protocol::Event::Enum as Event,
	Vocabulary::Record_Kind::Enum as Record_Kind,
};