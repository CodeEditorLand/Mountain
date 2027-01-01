//! # LibraryMountain::Vine::Server::RendererService::Session::Admission: bounded admission and cancel table
//!
//! ## Contract
//!
//! - `Outcome`: result of `Try_Admit`: `Admitted(Token)`, `Duplicate`, `Full`
//!   or `Closed`.
//! - `Struct::Try_Admit(RequestID) -> Outcome`: admits one request when the
//!   session is open, the id is not already in flight and the admitted count is
//!   below capacity; the admitted entry owns a fresh `CancellationToken`.
//! - `Struct::Cancel(RequestID) -> bool`: fires the token of a known in-flight
//!   request and reports whether the id was known; the entry stays tracked
//!   until `Complete` so duplicate ids are still refused while the cancelled
//!   task unwinds.
//! - `Struct::Complete(RequestID) -> bool`: removes one in-flight entry and
//!   reports whether it was present; never fires its token.
//! - `Struct::Close() -> usize`: marks the session closed, fires every
//!   in-flight token and empties the table; returns the number cancelled.
//!
//! ## Limits
//!
//! - Capacity is clamped to at least one.
//! - Pure synchronous state: no tasks, timers or locks; callers synchronise
//!   access to a shared instance.

/// Result of trying to admit one request into a renderer session.
#[derive(Debug)]
pub enum Outcome {
	/// The request was admitted and owns this cancellation token.
	Admitted(tokio_util::sync::CancellationToken),

	/// A request with the same identifier is already in flight.
	Duplicate,

	/// The admitted-request bound has been reached.
	Full,

	/// The session is closed and admits no further requests.
	Closed,
}

/// Bounded per-session admission and cancellation table.
#[derive(Debug)]
pub struct SessionAdmissionRow {
	/// Maximum number of admitted in-flight requests.
	Capacity: usize,

	/// Whether `Close` has run; a closed session admits nothing.
	Closed: bool,

	/// Admitted requests keyed by wire `RequestIdentifier`.
	InFlight: BBTreeMap<u64, tokio_util::sync::CancellationToken>,
}

impl SessionAdmissionRow {
	/// Builds an open session admitting at most `Capacity` requests (minimum
	/// one).
	pub fn New(Capacity: usize) -> Self {
		Self {
			Capacity: Capacity.max(1),

			Closed: false,

			InFlight: BBTreeMap::new(),
		}
	}

	/// Maximum number of admitted in-flight requests.
	pub fn Capacity(&self) -> usize { self.Capacity }

	/// Number of currently admitted in-flight requests.
	pub fn Len(&self) -> usize { self.InFlight.len() }

	/// Whether no request is currently admitted.
	pub fn Is_Empty(&self) -> bool { self.InFlight.is_empty() }

	/// Whether the session has been closed.
	pub fn Is_Closed(&self) -> bool { self.Closed }

	/// Whether `RequestID` is currently admitted (cancelled or not).
	pub fn Contains(&self, RequestID: u64) -> bool {
		self.InFlight.contains_key(&RequestID)
	}

	/// Returns the cancellation token of an admitted request, if present.
	pub fn Token(
		&self,

		RequestID: u64,
	) -> Option<tokio_util::sync::CancellationToken> {
		self.InFlight.get(&RequestID).cloned()
	}

	/// Tries to admit one request under a fresh cancellation token.
	pub fn Try_Admit(&mut self, RequestID: u64) -> Outcome {
		if self.Closed {
			return Outcome::Closed;
		}

		if self.InFlight.contains_key(&RequestID) {
			return Outcome::Duplicate;
		}

		if self.InFlight.len() >= self.Capacity {
			return Outcome::Full;
		}

		let Token = tokio_util::sync::CancellationToken::new();

		let _ = self.InFlight.insert(RequestID, Token.clone());

		Outcome::Admitted(Token)
	}

	/// Fires the token of a known in-flight request; returns `false` for an
	/// unknown id.
	pub fn Cancel(&mut self, RequestID: u64) -> bool {
		match self.InFlight.get(&RequestID) {
			Some(Token) => {
				Token.cancel();

				true
			},

			None => false,
		}
	}

	/// Removes one in-flight entry without firing its token.
	pub fn Complete(&mut self, RequestID: u64) -> bool {
		self.InFlight.remove(&RequestID).is_some()
	}

	/// Marks the session closed, fires every in-flight token and empties the
	/// table.
	pub fn Close(&mut self) -> usize {
		self.Closed = true;

		let Count = self.InFlight.len();

		for (_, Token) in std::mem::take(&mut self.InFlight) {
			Token.cancel();
		}

		Count
	}
}

use bbtree::unsync::BBTreeMap;
