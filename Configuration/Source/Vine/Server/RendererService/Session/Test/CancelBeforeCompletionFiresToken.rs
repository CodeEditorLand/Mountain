//! # LibraryMountain::Vine::Server::RendererService::Session::Test::CancelBeforeCompletionFiresToken: cancel before completion

#[test]
fn Fn() {

	let mut Session = Table::New(4);

	let Token = Admit(&mut Session, 7);

	assert!(!Token.is_cancelled());

	assert!(Session.Cancel(7));

	assert!(Token.is_cancelled(), "Cancel must fire the matching token");

	// The entry stays tracked until the task completes so the id cannot be
	// reused while the cancelled task unwinds.
	assert!(Session.Contains(7));

	assert!(Session.Cancel(7), "cancelling a tracked token is idempotent");

	assert!(Token.is_cancelled());

	assert!(Session.Complete(7));

	assert!(!Session.Contains(7));

	assert!(!Session.Cancel(7), "completed ids are unknown");
}

use super::{super::Admission::SessionAdmissionRow as Table, Admit};
