#[test]
pub fn Fn() {
	for Excluded in [
		Wire::IPC::Auth::Get_Sessions::Const,
		Wire::IPC::Auth::Create_Session::Const,
		Wire::IPC::Auth::Remove_Session::Const,
		Wire::IPC::Auth::Validate_Token::Const,
		Wire::IPC::Debug::Start_Debugging::Const,
		Wire::IPC::Debug::Stop_Debugging::Const,
		Wire::IPC::Debug::Get_Sessions::Const,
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