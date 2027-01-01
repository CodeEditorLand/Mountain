//! # LibraryMountain::Vine::Server::RendererService::Session::Test::BoundedAdmissionRefusesOverflow: capacity and duplicate refusal

#[test]
fn Fn() {

	let mut Session = Table::New(2);

	let First = Admit(&mut Session, 1);

	let Second = Admit(&mut Session, 2);

	assert_eq!(Session.Capacity(), 2);

	assert_eq!(Session.Len(), 2);

	assert!(matches!(Session.Try_Admit(3), Outcome::Full));

	assert_eq!(Session.Len(), 2);

	assert!(Session.Complete(1));

	assert!(!First.is_cancelled(), "completion must not cancel the token");

	assert_eq!(Session.Len(), 1);

	let Third = Admit(&mut Session, 3);

	assert_eq!(Session.Len(), 2);

	assert!(matches!(Session.Try_Admit(2), Outcome::Duplicate));

	assert!(!Second.is_cancelled());

	assert!(!Third.is_cancelled());

	// The duplicate refusal did not replace the existing token.
	assert!(Session.Cancel(2));

	assert!(Second.is_cancelled());

	assert!(!Third.is_cancelled());
}

use super::{
	super::Admission::{Outcome, SessionAdmissionRow as Table},
	Admit,
};
