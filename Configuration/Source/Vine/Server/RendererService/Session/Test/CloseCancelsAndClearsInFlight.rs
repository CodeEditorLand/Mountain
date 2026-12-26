//! # LibraryMountain::Vine::Server::RendererService::Session::Test::CloseCancelsAndClearsInFlight: stream close cleanup

#[test]
fn Fn() {

	let mut Session = Table::New(4);

	let First = Admit(&mut Session, 1);

	let Second = Admit(&mut Session, 2);

	let Third = Admit(&mut Session, 3);

	assert_eq!(Session.Len(), 3);

	assert_eq!(Session.Close(), 3);

	assert!(First.is_cancelled());

	assert!(Second.is_cancelled());

	assert!(Third.is_cancelled());

	assert!(Session.Is_Closed());

	assert!(Session.Is_Empty());

	assert_eq!(Session.Len(), 0);

	assert!(!Session.Contains(1));

	assert!(!Session.Cancel(1));

	assert!(matches!(Session.Try_Admit(4), Outcome::Closed));
}

use super::{
	super::Admission::{Outcome, Struct as Table},
	Admit,
};
