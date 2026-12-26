//! # LibraryMountain::IPC::TauriIPCServer::Server::TauriIPCServer::Test:
//! outbound queue policy tests
//!
//! ## Contract
//!
//! - Proves the default `MessageQueue` keeps the original `Vec` stack policy
//!   (append, pop newest, `insert(0, ..)`, `clear`) and the `ReactorIPC`
//!   `Reactor::Ring` policy (bounded capacity, drop-oldest on overflow, FIFO
//!   `pop_front`, `push_front` restore, `clear`).
//!
//! ## Limits
//!
//! - Pure queue-policy tests: they do not construct a Tauri server or emit
//!   events, so the async `SendMessage`/`ProcessMessageQueue` wrappers are
//!   exercised only through the queue operations they call.

#[cfg(not(feature = "ReactorIPC"))]
mod default_queue {
	use super::super::MessageQueue;

	use crate::IPC::TauriIPCServer::Server::TauriIPCMessage::Struct as TauriIPCMessage;

	fn message(channel:&str) -> TauriIPCMessage {
		TauriIPCMessage {
			channel:channel.to_string(),

			data:serde_json::Value::Null,

			sender:Some("mountain".to_string()),

			timestamp:0,
		}
	}

	/// Feature-off queue keeps the original `Vec` behavior exactly: `push`
	/// appends, `pop` returns the newest message, `insert(0, ..)` restores it,
	/// `len` counts and `clear` empties.
	#[test]
	fn default_queue_preserves_vec_stack_policy() {
		let mut queue:MessageQueue = Vec::new();

		assert!(queue.is_empty());

		assert_eq!(queue.len(), 0);

		queue.push(message("first"));

		queue.push(message("second"));

		queue.push(message("third"));

		assert_eq!(queue.len(), 3);

		let popped = queue.pop().expect("newest message");

		assert_eq!(popped.channel, "third");

		queue.insert(0, popped);

		assert_eq!(queue.len(), 3);

		assert_eq!(queue.pop().expect("restored newest").channel, "third");

		assert_eq!(queue.pop().expect("second").channel, "second");

		assert_eq!(queue.pop().expect("first").channel, "first");

		assert!(queue.pop().is_none());

		queue.push(message("cleared"));

		queue.clear();

		assert!(queue.is_empty());

		assert_eq!(queue.len(), 0);
	}
}

#[cfg(feature = "ReactorIPC")]
mod reactor_queue {
	use super::super::{MaxQueuedMessages, MessageQueue};

	use crate::IPC::TauriIPCServer::Server::TauriIPCMessage::Struct as TauriIPCMessage;

	fn message(index:usize) -> TauriIPCMessage {
		TauriIPCMessage {
			channel:format!("channel-{index}"),

			data:serde_json::Value::Null,

			sender:Some("mountain".to_string()),

			timestamp:index as u64,
		}
	}

	/// Feature-on queue is a bounded FIFO ring of `MaxQueuedMessages::Const`
	/// slots: pushing beyond capacity evicts the oldest message, and draining
	/// with `pop_front` yields the survivors oldest-first.
	#[test]
	fn reactor_queue_is_bounded_fifo_and_drops_oldest() {
		let capacity = MaxQueuedMessages::Const;

		assert_eq!(capacity, 1024);

		let mut queue:MessageQueue = MessageQueue::new(capacity);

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
			let drained = queue.pop_front().expect("queued message");

			assert_eq!(drained.channel, format!("channel-{index}"));
		}

		assert!(queue.is_empty());

		assert!(queue.pop_front().is_none());
	}

	/// A failed emit restores the just-popped message at the front with
	/// `push_front`; the pop freed a slot, so nothing is evicted and the next
	/// drain retries that message first.
	#[test]
	fn reactor_queue_push_front_restores_failed_message_without_eviction() {
		let capacity = MaxQueuedMessages::Const;

		let mut queue:MessageQueue = MessageQueue::new(capacity);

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

	/// `clear` empties the ring for disposal and leaves it reusable.
	#[test]
	fn reactor_queue_clear_empties_the_ring() {
		let mut queue:MessageQueue =
			MessageQueue::new(MaxQueuedMessages::Const);

		queue.push(message(0));

		queue.push(message(1));

		queue.clear();

		assert!(queue.is_empty());

		assert_eq!(queue.len(), 0);

		queue.push(message(2));

		assert_eq!(
			queue.pop_front().expect("queued after clear").channel,

			"channel-2"
		);
	}
}
