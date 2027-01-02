//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Unconditionally_Forwarded_SCM_Mutation_Is_Never_Admitted: `scm:createSourceControl` always forwards to Cocoon and is never admitted

#[test]
pub fn Fn() {
	assert_eq!(
		FamilyTierOf::Fn(Wire::SCM::Create_Source_Control::Const),
		None,
		"scm:createSourceControl always forwards to Cocoon on the Echo path"
	);

	assert!(!Applies::Fn(
		Wire::SCM::Create_Source_Control::Const,
		Native::Const
	));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::{
	super::DomainFastPath::{Applies, FamilyTierOf},
	Support::Native,
};
