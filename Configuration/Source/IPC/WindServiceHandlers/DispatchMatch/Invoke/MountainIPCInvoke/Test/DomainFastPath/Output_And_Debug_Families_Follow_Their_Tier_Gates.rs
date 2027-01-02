//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Output_And_Debug_Families_Follow_Their_Tier_Gates: output and debug families stay native until their own tier routes to Node

#[test]
pub fn Fn() {
	// The `output:*` and `debug:*` descriptor rows are landing separately,
	// so exercise the pure family/tier decision here; the end-to-end
	// `Applies::Fn` path composes it with the descriptor check.
	let OutputFamily = FamilyTierOf::Fn("output:create")
		.expect("output:create belongs to the output family");

	assert_eq!(OutputFamily, FamilyTier::Enum::Output);

	assert!(FamilyStaysNative::Fn(OutputFamily, Native::Const));

	assert!(FamilyStaysNative::Fn(
		OutputFamily,
		Tier::Struct {
			StorageToNode: true,
			SearchToNode: true,
			TerminalToNode: true,
			DebugToNode: true,
			..Native::Const
		}
	));

	assert!(!FamilyStaysNative::Fn(
		OutputFamily,
		Tier::Struct { OutputToNode: true, ..Native::Const }
	));

	let DebugFamily = FamilyTierOf::Fn("debug:getBreakpoints")
		.expect("debug:getBreakpoints belongs to the debug family");

	assert_eq!(DebugFamily, FamilyTier::Enum::Debug);

	assert!(FamilyStaysNative::Fn(DebugFamily, Native::Const));

	assert!(FamilyStaysNative::Fn(
		DebugFamily,
		Tier::Struct {
			StorageToNode: true,
			SearchToNode: true,
			TerminalToNode: true,
			OutputToNode: true,
			..Native::Const
		}
	));

	assert!(!FamilyStaysNative::Fn(
		DebugFamily,
		Tier::Struct { DebugToNode: true, ..Native::Const }
	));
}

use super::super::{
	super::DomainFastPath::{
		Applies,
		FamilyStaysNative,
		FamilyTier,
		FamilyTierOf,
		Tier,
	},
	Support::Native,
};
