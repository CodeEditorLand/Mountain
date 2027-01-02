#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::Configuration_On_Did_Change,
		Wire::Environment_Get,
		Wire::Workspaces_Get_Recently_Opened,
		Wire::Process_Get_Platform,
		Wire::Window_Get_Active_Window_Count,
		Wire::Keybinding_Add,
		Wire::Decorations_Set,
		Wire::Notification_Show,
		Wire::Progress_Begin,
	] {
		for Mask in 0..128u8 {
			assert!(
				Applies::Fn(UngatedWire, TierForMask::Fn(Mask)),
				"{UngatedWire} has no Node tier gate in this dispatcher"
			);
		}
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::Applies;

use super::super::Support::TierForMask;
