#[test]
pub fn Fn() {
	assert_eq!(
		FamilyTierOf::Fn(Wire::SCM_Create_Source_Control),
		None,
		"scm:createSourceControl always forwards to Cocoon on the Echo path"
	);

	assert!(!Applies::Fn(
		Wire::SCM_Create_Source_Control,
		Native::Const
	));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTierOf,
};

use super::super::Support::Native;
