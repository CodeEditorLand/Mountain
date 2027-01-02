#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::Keybinding_Add,
		Wire::Keybinding_Evaluate_When,
		Wire::Keybinding_Get_All,
		Wire::Keybinding_Lookup,
		Wire::Keybinding_Remove,
		Wire::Keybinding_Resolve,
		Wire::Decorations_Clear,
		Wire::Decorations_Get_Many,
		Wire::Decorations_Set,
	] {
		assert_eq!(
			FamilyTierOf::Fn(UngatedWire),
			Some(FamilyTier::Enum::Ungated),
			"{UngatedWire} reaches a native Echo arm without a Tier* gate"
		);

		for Mask in 0..128u8 {
			assert!(
				Applies::Fn(UngatedWire, TierForMask::Fn(Mask)),
				"{UngatedWire} is descriptor-backed and ignores tier routing mask {Mask}"
			);
		}
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTier,
	FamilyTierOf,
};

use super::super::Support::TierForMask;
