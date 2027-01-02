#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::IPC::Notification::Show::Const,
		Wire::IPC::Notification::Show_Progress::Const,
		Wire::IPC::Notification::Update_Progress::Const,
		Wire::IPC::Notification::End_Progress::Const,
		Wire::IPC::Progress::Begin::Const,
		Wire::IPC::Progress::End::Const,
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

	// `progress:report` is high-frequency (short-circuited above this hook)
	// and has no descriptor row, so the family prefix never admits it.
	assert_eq!(
		FamilyTierOf::Fn(Wire::IPC::Progress::Report::Const),
		Some(FamilyTier::Enum::Ungated)
	);

	assert!(!Applies::Fn(Wire::IPC::Progress::Report::Const, Native::Const));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTier,
	FamilyTierOf,
};

use super::super::Support::{Native, TierForMask};