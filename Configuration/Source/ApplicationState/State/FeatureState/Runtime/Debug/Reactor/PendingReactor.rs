//! # LibraryMountain::ApplicationState::State::FeatureState::Runtime::Debug::Reactor::PendingReactor: PendingReactor

/// Typed reactor that solely owns the pending DAP request senders and the
/// monotonic DAP sequence counter.
///
/// Senders never leave the actor except by being resolved or dropped; the
/// published snapshot carries only pending ids and the next sequence.
pub struct PendingReactor {
	/// Pending awaited DAP responses keyed by request `seq`.
	Pending: BBTreeMap<u64, oneshot::Sender<Value>>,

	/// Next DAP request sequence to allocate.
	NextSeq: u64,

	/// Latest-value cell shared with the handle's snapshot readers.
	Snapshot: Latest<Arc<PendingSnapshot>>,
}

impl PendingReactor {
	/// Creates a reactor owning the pending map and next sequence from
	/// `Initial`, publishing snapshots to `Snapshot`.
	///
	/// The pending map always starts empty because senders are never stored
	/// in a snapshot.
	pub fn new(
		Initial: Arc<PendingSnapshot>,

		Snapshot: Latest<Arc<PendingSnapshot>>,
	) -> Self {
		Self {
			Pending: BBTreeMap::new(),

			NextSeq: Initial.NextDAPSeq,

			Snapshot,
		}
	}

	/// Publishes a new immutable snapshot of the pending ids and next
	/// sequence.
	fn Publish(&self) {
		let IDs: BBTreeSet<u64> = self.Pending.keys().copied().collect();

		self.Snapshot.publish(Arc::new(PendingSnapshot {
			PendingDAPRequests: IDs,

			NextDAPSeq: self.NextSeq,
		}));
	}
}

impl Reactor for PendingReactor {
	type Command = PendingCommand;

	type Event = ();

	fn handle(
		&mut self,

		command: Self::Command,

		_out: &mut Outbox<Self::Event>,
	) {
		match command {
			PendingCommand::NextSequence { reply } => {
				let Seq = self.NextSeq;

				// Matches `AtomicU64::fetch_add(1, SeqCst)`: return the
				// previous value and wrap on overflow.
				self.NextSeq = self.NextSeq.wrapping_add(1);

				self.Publish();

				let _ = reply.send(Seq);
			},

			PendingCommand::Register { seq, sender, reply } => {
				// Inserting over an existing sequence drops the replaced
				// sender, closing the previous waiter.
				self.Pending.insert(seq, sender);

				self.Publish();

				let _ = reply.send(());
			},

			PendingCommand::Resolve { seq, message, reply } => {
				let Delivered = match self.Pending.remove(&seq) {
					Some(Sender) => Sender.send(message).is_ok(),

					None => false,
				};

				self.Publish();

				let _ = reply.send(Delivered);
			},

			PendingCommand::Cancel { seq, reply } => {
				// Dropping the removed sender wakes its receiver with a
				// closed-channel error.
				self.Pending.remove(&seq);

				self.Publish();

				let _ = reply.send(());
			},
		}
	}
}

use std::sync::Arc;

use ::Reactor::Actor::Outbox::Outbox;
use ::Reactor::Actor::Reactor::Reactor;
use ::Reactor::Latest::Latest;
use serde_json::Value;
use bbtree::unsync::{BBTreeMap, BBTreeSet};
use tokio::sync::oneshot;

use super::{PendingCommand::PendingCommand, PendingSnapshot::PendingSnapshot};
