#[test]
pub fn Fn() {
	for GitWire in [
		Wire::Git_Cancel,
		Wire::Git_Checkout,
		Wire::Git_Clone,
		Wire::Git_Exec,
		Wire::Git_Fetch,
		Wire::Git_Is_Available,
		Wire::Git_Pull,
		Wire::Git_Push,
		Wire::Git_Rev_List_Count,
		Wire::Git_Rev_Parse,
	] {
		assert!(
			Applies::Fn(GitWire, Native::Const),
			"{GitWire} is interceptable when TierSCM is native"
		);

		assert!(
			Applies::Fn(
				GitWire,
				Tier::Struct {
					StorageToNode: true,
					SearchToNode: true,
					TerminalToNode: true,
					OutputToNode: true,
					DebugToNode: true,
					..Native::Const
				}
			),
			"{GitWire} ignores every tier but TierSCM"
		);

		assert!(
			!Applies::Fn(
				GitWire,
				Tier::Struct { GitToNode: true, ..Native::Const }
			),
			"{GitWire} must reach Cocoon when TierSCM routes to Node"
		);
	}

	// `git:status` is not a Vocabulary/Channel wire and has no descriptor
	// row, so the family prefix never admits it.
	assert_eq!(
		FamilyTierOf::Fn("git:status"),
		Some(FamilyTier::Enum::Git)
	);

	assert!(!Applies::Fn("git:status", Native::Const));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTier,
	FamilyTierOf,
	Tier,
};

use super::super::Support::Native;
