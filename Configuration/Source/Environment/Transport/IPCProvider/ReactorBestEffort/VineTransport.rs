//! # LibraryMountain::Environment::Transport::IPCProvider::ReactorBestEffort::VineTransport: Vine-backed delivery port
//!
//! ## Contract
//!
//! - `is_connected` MUST delegate to
//!   `Vine::Client::Connection::IsClientConnected::Fn`.
//! - `deliver` MUST delegate to `Vine::Client::Dispatch::SendNotification::Fn`
//!   and return its `VineError` unchanged.
//! - `enqueue_offline` MUST reuse the existing `Queue::Operations::Enqueue::Fn`
//!   offline queue (bounded 64 per sidecar with its own flusher) and return the
//!   depth it reports.
//! - `is_retryable` MUST be true only for errors where nothing was sent:
//!   `ClientNotConnected`, `ConnectionFailed`, `ConnectionLost`,
//!   `RequestTimeout`, `TonicTransportError`, `Delivery(NotAdmitted)` and
//!   `Delivery(NotSent)`; it MUST be false for `RPCError`, `MessageTooLarge`,
//!   `SerializationError`, `Delivery(StreamClosed)` and `Delivery(Timeout)`
//!   (which may already have delivered) and every other variant.
//! - `note_gap` MUST log the gap through `dev_log!`.
//!
//! ## Limits
//!
//! - Production adapter only; `enqueue_offline` calls the existing queue, which
//!   spawns its flusher on the current Tokio runtime, so the worker calling it
//!   must run inside a runtime (it does).
//! - No extra connection check or health probe is performed here.

use Vine::{
	Client,
	Error::{Delivery::ErrorDelivery as Delivery, VineError::ErrorVineError as VineError},
};

use super::{super::Queue, Gap, Job, Transport};

use crate::dev_log;

/// The production `Transport` backed by Vine and the existing offline queue.
pub struct VineTransport;

impl Transport for VineTransport {

	type Error = VineError;

	fn is_connected(&self, sidecar:&str) -> bool {
		Client::Connection::IsClientConnected::Fn(sidecar)
	}

	async fn deliver(&self, job:Job) -> Result<(), Self::Error> {
		Client::Dispatch::SendNotification::Fn(
			job.sidecar,

			job.method,

			job.parameters,
		)
		.await
	}

	fn enqueue_offline(&self, job:Job) -> usize {
		let sidecar = job.sidecar.clone();

		let depth = Queue::Operations::Enqueue::Fn(
			&sidecar,

			job.method,

			job.parameters,
		);

		dev_log!(
			"ipc",

			"sidecar '{}' not connected; best-effort proactor parked \
			 notification in the offline queue (depth {})",
			sidecar,

			depth
		);

		depth
	}

	fn is_retryable(&self, error:&Self::Error) -> bool {
		matches!(
			error,

			VineError::ClientNotConnected(_)
				| VineError::ConnectionFailed { .. }
				| VineError::ConnectionLost(_)
				| VineError::RequestTimeout { .. }
				| VineError::TonicTransportError(_)
				| VineError::Delivery(Delivery::NotAdmitted(_))
				| VineError::Delivery(Delivery::NotSent(_))
		)
	}

	fn note_gap(&self, gap:&Gap) {
		dev_log!(
			"ipc",

			"warn: best-effort notification gap ({}) for sidecar '{}' method \
			 '{}': {} (attempts {})",
			gap.kind.as_str(),

			gap.sidecar,

			gap.method,

			gap.detail,

			gap.attempts
		);
	}
}
