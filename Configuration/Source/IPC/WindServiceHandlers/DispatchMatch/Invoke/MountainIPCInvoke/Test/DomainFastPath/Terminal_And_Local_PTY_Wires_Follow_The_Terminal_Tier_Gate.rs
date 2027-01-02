//! # LibraryMountain::IPC::WindServiceHandlers::DispatchMatch::Invoke::MountainIPCInvoke::Test::DomainFastPath::Terminal_And_Local_PTY_Wires_Follow_The_Terminal_Tier_Gate: terminal and local PTY wires follow the terminal tier gate and ignore every other tier

#[test]
pub fn Fn() {
	for TerminalWire in [
		Wire::Terminal::Create::Const,
		Wire::Terminal::Dispose::Const,
		Wire::Terminal::Hide::Const,
		Wire::Terminal::Send_Text::Const,
		Wire::Terminal::Show::Const,
		Wire::Local_PTY::Acknowledge_Data_Event::Const,
		Wire::Local_PTY::Get_Profiles::Const,
		Wire::Local_PTY::Get_Terminal_Layout_Info::Const,
		Wire::Local_PTY::Start::Const,
		Wire::Local_PTY::Set_Active::Const,
		Wire::Local_PTY::Set_CWD::Const,
		Wire::Local_PTY::Set_Interacted::Const,
		Wire::Local_PTY::Set_Shell_Integration_Active::Const,
		Wire::Local_PTY::Update_Property::Const,
		Wire::Local_PTY::Shell_Execution_Start::Const,
		Wire::Local_PTY::Shell_Execution_End::Const,
		Wire::Local_PTY::Free_Port_Kill_Process::Const,
		Wire::Local_PTY::Revive_Terminal_Processes::Const,
	] {
		assert!(
			Applies::Fn(TerminalWire, Native::Const),
			"{TerminalWire} is interceptable when TierTerminal is native"
		);

		assert!(
			Applies::Fn(
				TerminalWire,
				Tier::Struct {
					StorageToNode: true,
					SearchToNode: true,
					OutputToNode: true,
					DebugToNode: true,
					GitToNode: true,
					..Native::Const
				}
			),
			"{TerminalWire} ignores every tier but TierTerminal"
		);

		assert!(
			!Applies::Fn(
				TerminalWire,
				Tier::Struct { TerminalToNode: true, ..Native::Const }
			),
			"{TerminalWire} must reach Cocoon when TierTerminal routes to Node"
		);

		assert!(!Applies::Fn(
			TerminalWire,
			Tier::Struct {
				StorageToNode: true,
				SearchToNode: true,
				TerminalToNode: true,
				OutputToNode: true,
				DebugToNode: true,
				GitToNode: false,
			}
		));
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::{
	super::DomainFastPath::{Applies, Tier},
	Support::Native,
};
