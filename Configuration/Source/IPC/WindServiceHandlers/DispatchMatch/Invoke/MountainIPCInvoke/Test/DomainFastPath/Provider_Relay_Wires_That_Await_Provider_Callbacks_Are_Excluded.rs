#[test]
pub fn Fn() {
	for Excluded in [
		Wire::Auth_Get_Sessions,
		Wire::Auth_Create_Session,
		Wire::Auth_Remove_Session,
		Wire::Auth_Validate_Token,
		Wire::Debug_Start_Debugging,
		Wire::Debug_Stop_Debugging,
		Wire::Debug_Get_Sessions,
	] {
		assert_eq!(
			FamilyTierOf::Fn(Excluded),
			None,
			"{Excluded} awaits a provider callback on the Echo path"
		);

		for Mask in 0..128u8 {
			assert!(!Applies::Fn(Excluded, TierForMask::Fn(Mask)));
		}
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTierOf,
};

use super::super::Support::TierForMask;
