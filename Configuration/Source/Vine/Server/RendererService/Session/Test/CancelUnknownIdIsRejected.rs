//! # LibraryMountain::Vine::Server::RendererService::Session::Test::CancelUnknownIdIsRejected: cancel unknown id

#[test]
fn Fn() {

	let mut Session = Table::New(4);

	assert!(!Session.Cancel(99));

	let Token = Admit(&mut Session, 1);

	assert!(!Session.Cancel(2));

	assert!(!Token.is_cancelled());

	assert_eq!(Session.Len(), 1);

	assert!(Session.Contains(1));
}

use super::{super::Admission::Struct as Table, Admit};
