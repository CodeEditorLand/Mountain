//! # LibraryMountain::Vine::Server::RendererService::Session::Test: session admission tests

mod BoundedAdmissionRefusesOverflow;

mod CancelBeforeCompletionFiresToken;

mod CancelUnknownIDIsRejected;

mod CloseCancelsAndClearsInFlight;

use super::Admission::{Outcome, SessionAdmissionRow as Table};

/// Admits `RequestID` or panics with the unexpected outcome.
fn Admit(
	Session: &mut Table,

	RequestID: u64,
) -> tokio_util::sync::CancellationToken {
	match Session.Try_Admit(RequestID) {
		Outcome::Admitted(Token) => Token,

		Other => panic!("expected admission for {RequestID}, got {Other:?}"),
	}
}
