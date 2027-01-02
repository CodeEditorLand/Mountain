//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Provider_Backed_Decoration_Read_Is_Excluded_From_The_Fast_Path: `decorations:get` queries a Cocoon provider on a cache miss and is never intercepted

#[test]
pub fn Fn() {
	assert_eq!(
		FamilyTierOf::Fn(Wire::Decorations::Get::Const),
		None,
		"decorations:get queries a Cocoon provider on a cache miss"
	);

	for Mask in 0..128u8 {
		assert!(!Applies::Fn(
			Wire::Decorations::Get::Const,
			TierForMask::Fn(Mask)
		));
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::{
	super::DomainFastPath::{Applies, FamilyTierOf},
	Support::TierForMask,
};
