//! # LibraryMountain::Vine::Server::RendererService::Session::Test::CloseCancelsAndClearsInFlight: stream close cleanup

#[test]
fn Fn() {

	let mut Session = Table::New(4);

	assert_eq!(Session.Len(), 3);

	assert_eq!(Session.Close(), 3);

	assert!(Admit(&mut Session, 1).is_cancelled());

	assert!(Admit(&mut Session, 2).is_cancelled());

	assert!(Admit(&mut Session, 3).is_cancelled());

	assert!(Session.Is_Closed());

	assert!(Session.Is_Empty());

	assert_eq!(Session.Len(), 0);

	assert!(!Session.Contains(1));

	assert!(!Session.Cancel(1));

	assert!(matches!(Session.Try_Admit(4), Outcome::Closed));
}

use super::{
	super::Admission::{Outcome, SessionAdmissionRow as Table},
	Admit,
};
