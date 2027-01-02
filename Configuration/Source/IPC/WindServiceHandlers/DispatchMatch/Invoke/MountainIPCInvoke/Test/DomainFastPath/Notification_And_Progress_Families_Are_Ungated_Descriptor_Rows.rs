//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Notification_And_Progress_Families_Are_Ungated_Descriptor_Rows: notification and progress wires are ungated descriptor rows; progress report is not native

#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::Notification::Show::Const,
		Wire::Notification::Show_Progress::Const,
		Wire::Notification::Update_Progress::Const,
		Wire::Notification::End_Progress::Const,
		Wire::Progress::Begin::Const,
		Wire::Progress::End::Const,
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
		FamilyTierOf::Fn(Wire::Progress::Report::Const),
		Some(FamilyTier::Enum::Ungated)
	);

	assert!(!Applies::Fn(Wire::Progress::Report::Const, Native::Const));
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::{
	super::DomainFastPath::{Applies, FamilyTier, FamilyTierOf},
	Support::{Native, TierForMask},
};
