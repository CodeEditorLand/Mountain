//! # LibraryMountain::Vine::Server::RendererService::Session::Test::CancelUnknownIDIsRejected: cancel unknown id

#[test]
fn Fn() {

	let mut Session = Table::New(4);

	assert!(!Session.Cancel(99));

	assert!(!Session.Cancel(2));

	assert!(!Admit(&mut Session, 1).is_cancelled());

	assert_eq!(Session.Len(), 1);

	assert!(Session.Contains(1));
}

use super::{super::Admission::SessionAdmissionRow as Table, Admit};
