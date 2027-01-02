#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::Configuration::On_Did_Change::Const,
		Wire::Environment::Get::Const,
		Wire::Workspaces::Get_Recently_Opened::Const,
		Wire::Process::Get_Platform::Const,
		Wire::Window::Get_Active_Window_Count::Const,
		Wire::Keybinding::Add::Const,
		Wire::Decorations::Set::Const,
		Wire::Notification::Show::Const,
		Wire::Progress::Begin::Const,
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
