#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::Notification_Show,
		Wire::Notification_Show_Progress,
		Wire::Notification_Update_Progress,
		Wire::Notification_End_Progress,
		Wire::Progress_Begin,
		Wire::Progress_End,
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
		FamilyTierOf::Fn(Wire::Progress_Report),
		Some(FamilyTier::Enum::Ungated)
	);

	assert!(!Applies::Fn(Wire::Progress_Report, Native::Const));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTier,
	FamilyTierOf,
};

use super::super::Support::{Native, TierForMask};
