#[test]
pub fn Fn() {
	for UngatedWire in [
		Wire::IPC::Configuration::On_Did_Change::Const,
		Wire::IPC::Environment::Get::Const,
		Wire::IPC::Workspaces::Get_Recently_Opened::Const,
		Wire::IPC::Process::Get_Platform::Const,
		Wire::IPC::Window::Get_Active_Window_Count::Const,
		Wire::IPC::Keybinding::Add::Const,
		Wire::IPC::Decorations::Set::Const,
		Wire::IPC::Notification::Show::Const,
		Wire::IPC::Progress::Begin::Const,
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