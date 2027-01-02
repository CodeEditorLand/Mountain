//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Keybinding_And_Decorations_Families_Are_Ungated_Descriptor_Rows: keybinding and decorations wires are ungated descriptor rows that ignore every routing mask

#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::Keybinding::Add::Const,
		Wire::Keybinding::Evaluate_When::Const,
		Wire::Keybinding::Get_All::Const,
		Wire::Keybinding::Lookup::Const,
		Wire::Keybinding::Remove::Const,
		Wire::Keybinding::Resolve::Const,
		Wire::Decorations::Clear::Const,
		Wire::Decorations::Get_Many::Const,
		Wire::Decorations::Set::Const,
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

use super::super::{
	super::DomainFastPath::{Applies, FamilyTier, FamilyTierOf},
	Support::TierForMask,
};
