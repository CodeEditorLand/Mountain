//! # LibraryMountain::IPC::WindServiceHandlers::ExtensionManagement::InstallProactor::Ticket: caller handle to one flight
//!
//! ## Contract
//!
//! - `Ticket` is the caller's handle to one submitted flight: its logical
//!   `FlightKey`, the current generational `RequestKey` when admitted, whether
//!   the caller coalesced onto an existing flight, and the one-shot receiver of
//!   the settled `Outcome`.
//! - `Wait(self)` awaits the single settlement and returns the `Outcome`; a
//!   dropped or closed waiter channel (coordinator gone) resolves as
//!   `Outcome::Gap(InstallGap::Closed)` rather than hanging.
//! - Dropping an unawaited `Ticket` detaches only that caller: the shared
//!   flight keeps running for every other waiter (single-flight work is not
//!   owned by one caller). Explicit cancellation is `Runtime::Cancel(key)` /
//!   `Runtime::Cancel_All()` / `Runtime::Shutdown()`.
//!
//! ## Limits
//!
//! - Not `Clone`: each coalesced caller holds its own `Ticket` with its own
//!   one-shot receiver; the coordinator fans the outcome out to all of them.
//! - A caller that never awaits a ticket and never drops it keeps a waiter slot
//!   in the bounded per-flight waiter list until it drops.

/// Caller handle to one submitted flight.
pub struct Ticket {
	/// Logical single-flight key of the flight.
	key: FlightKey,

	/// Generational key of the live operation when this ticket was issued.
	request: Option<RequestKey>,

	/// One-shot receiver of the flight's settlement.
	receiver: Option<oneshot::Receiver<Outcome>>,

	/// Whether this caller coalesced onto an existing flight.
	coalesced: bool,
}

impl Ticket {
	/// Build one ticket for a caller attached to a flight.
	pub(crate) fn New(
		key: FlightKey,

		request: Option<RequestKey>,

		receiver: oneshot::Receiver<Outcome>,

		coalesced: bool,
	) -> Self {
		Self { key, request, receiver: Some(receiver), coalesced }
	}

	/// Logical single-flight key of this ticket's flight.
	pub fn Key(&self) -> &FlightKey { &self.key }

	/// Generational key of the live operation when this ticket was issued
	/// (`None` while the flight is queued).
	pub fn Request(&self) -> Option<RequestKey> { self.request }

	/// Whether this caller coalesced onto an existing active or queued flight.
	pub fn Coalesced(&self) -> bool { self.coalesced }

	/// Await the flight's single settlement.
	pub async fn Wait(mut self) -> Outcome {
		match self.receiver.take() {
			Some(receiver) => {
				match receiver.await {
					Ok(outcome) => outcome,

					Err(_) => Outcome::Gap(InstallGap::Closed),
				}
			},

			None => Outcome::Gap(InstallGap::Closed),
		}
	}
}

use Reactor::RequestSlab::RequestKey;
use tokio::sync::oneshot;

use super::{
	Key::FlightKey,
	Outcome::{InstallGap, Outcome},
};
