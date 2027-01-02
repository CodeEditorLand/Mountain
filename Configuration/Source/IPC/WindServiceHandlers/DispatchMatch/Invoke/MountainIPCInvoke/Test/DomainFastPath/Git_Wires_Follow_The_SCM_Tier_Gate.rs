//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Git_Wires_Follow_The_SCM_Tier_Gate: Git wires follow the SCM tier gate and ignore every other tier

#[test]
pub fn Fn() {
	for GitWire in [
		Wire::Git::Cancel::Const,
		Wire::Git::Checkout::Const,
		Wire::Git::Clone::Const,
		Wire::Git::Exec::Const,
		Wire::Git::Fetch::Const,
		Wire::Git::Is_Available::Const,
		Wire::Git::Pull::Const,
		Wire::Git::Push::Const,
		Wire::Git::Rev_List_Count::Const,
		Wire::Git::Rev_Parse::Const,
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
	assert_eq!(FamilyTierOf::Fn("git:status"), Some(FamilyTier::Enum::Git));

	assert!(!Applies::Fn("git:status", Native::Const));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::{
	super::DomainFastPath::{Applies, FamilyTier, FamilyTierOf, Tier},
	Support::Native,
};
