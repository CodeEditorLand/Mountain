#[test]
pub fn Fn() {
	assert_eq!(
		FamilyTierOf::Fn(Wire::IPC::SCM::Create_Source_Control::Const),
		None,
		"scm:createSourceControl always forwards to Cocoon on the Echo path"
	);

	assert!(!Applies::Fn(
		Wire::IPC::SCM::Create_Source_Control::Const,
		Native::Const
	));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTierOf,
};

use super::super::Support::Native;