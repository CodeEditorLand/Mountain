#[test]
pub fn Fn() {
	assert_eq!(
		FamilyTierOf::Fn(Wire::IPC::Decorations::Get::Const),
		None,
		"decorations:get queries a Cocoon provider on a cache miss"
	);

	for Mask in 0..128u8 {
		assert!(!Applies::Fn(
			Wire::IPC::Decorations::Get::Const,
			TierForMask::Fn(Mask)
		));
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTierOf,
};

use super::super::Support::TierForMask;