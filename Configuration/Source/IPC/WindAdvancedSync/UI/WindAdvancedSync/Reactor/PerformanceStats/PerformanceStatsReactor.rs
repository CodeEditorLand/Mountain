//! # LibraryMountain::IPC::WindAdvancedSync::UI::WindAdvancedSync::Reactor::PerformanceStats::PerformanceStatsReactor: PerformanceStatsReactor

use std::{
	sync::Arc,
	time::{SystemTime, UNIX_EPOCH},
};

use ::Reactor::{
	Actor::{Outbox, Reactor},
	Latest,
};

use super::Command::Command;

use crate::IPC::AdvancedFeatures::PerformanceStats::Struct as PerformanceStats;

/// Typed reactor that solely owns the performance-stats aggregate.
///
/// The aggregate starts as the snapshot handed over at spawn time. Afterwards
/// this actor is the only writer: every `Tick` swaps in a new immutable
/// `Arc<PerformanceStats>` and publishes it to the shared `Latest` before
/// replying.
pub struct PerformanceStatsReactor {

	/// The performance-stats aggregate owned by this actor.
	State:Arc<PerformanceStats>,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot:Latest<Arc<PerformanceStats>>,
}

impl PerformanceStatsReactor {

	/// Creates a reactor owning `Initial` and publishing snapshots to
	/// `Snapshot`.
	pub fn new(
		Initial:Arc<PerformanceStats>,

		Snapshot:Latest<Arc<PerformanceStats>>,
	) -> Self {
		Self { State:Initial, Snapshot }
	}

	/// Replaces the actor-owned aggregate with `Next` and publishes it to the
	/// shared latest-value cell.
	fn Publish(&mut self, Next:PerformanceStats) {
		let Published = Arc::new(Next);

		self.State = Arc::clone(&Published);

		self.Snapshot.publish(Published);
	}
}

impl Reactor for PerformanceStatsReactor {

	type Command = Command;

	type Event = ();

	fn handle(&mut self, command:Self::Command, _out:&mut Outbox<Self::Event>) {
		match command {
			Command::Tick { reply } => {
				let mut Next = (*self.State).clone();

				Next.last_update = SystemTime::now()
					.duration_since(UNIX_EPOCH)
					.unwrap_or_default()
					.as_millis() as u64;

				Next.connection_uptime += 10;

				let Payload = serde_json::to_value(&Next).ok();

				self.Publish(Next);

				let _ = reply.send(Payload);
			},
		}
	}
}
