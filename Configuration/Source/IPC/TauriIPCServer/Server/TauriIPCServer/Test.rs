//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Test:: outbound queue policy tests
//! outbound queue policy tests
//!
//! ## Contract
//!
//! - Proves the single `MessageQueue` owner used in every build is the bounded
//!   `Reactor::Ring` policy: capacity `MaxQueuedMessages::Const` (1024),
//!   drop-oldest on overflow with a counted eviction, FIFO `pop_front`,
//!   `push_front` restore of a failed message, and `clear`.
//!
//! ## Limits
//!
//! - Pure queue-policy tests: they do not construct a Tauri server or emit
//!   events, so the async `SendMessage`/`ProcessMessageQueue` wrappers are
//!   exercised only through the queue operations they call.

mod queue {
	use super::super::{MaxQueuedMessages, MessageQueue};
	use crate::IPC::TauriIPCServer::Server::TauriIPCMessage::ServerTauriIPCMessage as TauriIPCMessage;

	fn message(index: usize) -> TauriIPCMessage {
		TauriIPCMessage {
			channel: format!("channel-{index}"),

			data: serde_json::Value::Null,

			sender: Some("mountain".to_string()),

			timestamp: index as u64,
		}
	}

	/// The queue is a bounded FIFO ring of `MaxQueuedMessages::Const` slots:
	/// pushing beyond capacity evicts the oldest message and counts it, and
	/// draining with `pop_front` yields the survivors oldest-first.
	#[test]
	fn outbound_queue_is_bounded_fifo_and_drops_oldest() {
		let capacity = MaxQueuedMessages::Const;

		assert_eq!(capacity, 1024);

		assert_eq!(
			capacity,
			Common::Generated::TransportPolicy::TAURI_OUTBOUND_QUEUE_CAPACITY
		);

		let mut queue: MessageQueue = MessageQueue::new(capacity);

		assert_eq!(queue.capacity(), capacity);

		assert!(queue.is_empty());

		assert_eq!(queue.len(), 0);

		for index in 0..capacity {
			assert!(queue.push(message(index)).is_none());
		}

		assert_eq!(queue.len(), capacity);

		assert_eq!(queue.dropped(), 0);

		// One push past capacity evicts the oldest queued message.
		let evicted = queue.push(message(capacity)).expect("oldest evicted");

		assert_eq!(evicted.channel, "channel-0");

		assert_eq!(queue.len(), capacity);

		assert_eq!(queue.dropped(), 1);

		// Draining returns the survivors oldest-first: 1..=capacity.
		for index in 1..=capacity {
			assert_eq!(
				queue.pop_front().expect("queued message").channel,
				format!("channel-{index}")
			);
		}

		assert!(queue.is_empty());

		assert!(queue.pop_front().is_none());
	}

	/// Negative control: the queue never grows past its policy capacity.
	/// Repeated overflow keeps `len == capacity`, counts every eviction, and
	/// retains exactly the newest messages in FIFO order.
	#[test]
	fn outbound_queue_never_grows_past_capacity_and_counts_every_eviction() {
		let capacity = MaxQueuedMessages::Const;

		let mut queue: MessageQueue = MessageQueue::new(capacity);

		let overflow = 3;

		for index in 0..capacity + overflow {
			let evicted = queue.push(message(index));

			if index < capacity {
				assert!(evicted.is_none());
			} else {
				assert_eq!(
					evicted.expect("oldest evicted").channel,
					format!("channel-{}", index - capacity)
				);
			}

			assert!(queue.len() <= capacity);
		}

		assert_eq!(queue.len(), capacity);

		assert_eq!(queue.dropped(), overflow as u64);

		for index in overflow..capacity + overflow {
			assert_eq!(
				queue.pop_front().expect("retained message").channel,
				format!("channel-{index}")
			);
		}

		assert!(queue.is_empty());
	}

	/// A failed emit restores the just-popped message at the front with
	/// `push_front`; the pop freed a slot, so nothing is evicted and the next
	/// drain retries that message first.
	#[test]
	fn outbound_queue_push_front_restores_failed_message_without_eviction() {
		let capacity = MaxQueuedMessages::Const;

		let mut queue: MessageQueue = MessageQueue::new(capacity);

		for index in 0..capacity {
			assert!(queue.push(message(index)).is_none());
		}

		let failed = queue.pop_front().expect("oldest message");

		assert_eq!(failed.channel, "channel-0");

		assert_eq!(queue.len(), capacity - 1);

		assert!(queue.push_front(failed).is_none());

		assert_eq!(queue.len(), capacity);

		assert_eq!(queue.dropped(), 0);

		assert_eq!(
			queue.pop_front().expect("restored message").channel,
			"channel-0"
		);

		assert_eq!(
			queue.pop_front().expect("next message").channel,
			"channel-1"
		);
	}

	/// `clear` empties the ring for disposal and leaves it reusable; the
	/// cumulative dropped count is not reset by `clear`.
	#[test]
	fn outbound_queue_clear_empties_ring_and_keeps_dropped_count() {
		let capacity = MaxQueuedMessages::Const;

		let mut queue: MessageQueue = MessageQueue::new(capacity);

		for index in 0..capacity + 1 {
			queue.push(message(index));
		}

		assert_eq!(queue.dropped(), 1);

		queue.clear();

		assert!(queue.is_empty());

		assert_eq!(queue.len(), 0);

		assert_eq!(queue.dropped(), 1);

		queue.push(message(2));

		assert_eq!(
			queue.pop_front().expect("queued after clear").channel,
			"channel-2"
		);
	}

	/// Negative control: a zero-capacity ring retains nothing and counts each
	/// refused value, proving eviction accounting is owned by `Reactor::Ring`
	/// rather than a silent discard path.
	#[test]
	fn outbound_queue_zero_capacity_retains_nothing_and_counts_refusal() {
		let mut queue: MessageQueue = MessageQueue::new(0);

		let refused =
			queue.push(message(0)).expect("refused when capacity is zero");

		assert_eq!(refused.channel, "channel-0");

		assert!(queue.is_empty());

		assert_eq!(queue.len(), 0);

		assert_eq!(queue.dropped(), 1);

		assert!(queue.pop_front().is_none());
	}
}
