#[test]
pub fn Fn() {
	for TerminalWire in [
		Wire::IPC::Terminal::Create::Const,
		Wire::IPC::Terminal::Dispose::Const,
		Wire::IPC::Terminal::Hide::Const,
		Wire::IPC::Terminal::Send_Text::Const,
		Wire::IPC::Terminal::Show::Const,
		Wire::IPC::Local_PTY::Acknowledge_Data_Event::Const,
		Wire::IPC::Local_PTY::Get_Profiles::Const,
		Wire::IPC::Local_PTY::Get_Terminal_Layout_Info::Const,
		Wire::IPC::Local_PTY::Start::Const,
		Wire::IPC::Local_PTY::Set_Active::Const,
		Wire::IPC::Local_PTY::Set_CWD::Const,
		Wire::IPC::Local_PTY::Set_Interacted::Const,
		Wire::IPC::Local_PTY::Set_Shell_Integration_Active::Const,
		Wire::IPC::Local_PTY::Update_Property::Const,
		Wire::IPC::Local_PTY::Shell_Execution_Start::Const,
		Wire::IPC::Local_PTY::Shell_Execution_End::Const,
		Wire::IPC::Local_PTY::Free_Port_Kill_Process::Const,
		Wire::IPC::Local_PTY::Revive_Terminal_Processes::Const,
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

use super::super::super::DomainFastPath::{
	Applies,
	Tier,
};

use super::super::Support::Native;