#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::IPC::Keybinding::Add::Const,
		Wire::IPC::Keybinding::Evaluate_When::Const,
		Wire::IPC::Keybinding::Get_All::Const,
		Wire::IPC::Keybinding::Lookup::Const,
		Wire::IPC::Keybinding::Remove::Const,
		Wire::IPC::Keybinding::Resolve::Const,
		Wire::IPC::Decorations::Clear::Const,
		Wire::IPC::Decorations::Get_Many::Const,
		Wire::IPC::Decorations::Set::Const,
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