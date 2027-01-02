#[test]
pub fn Fn() {
	for TerminalWire in [
		Wire::Terminal_Create,
		Wire::Terminal_Dispose,
		Wire::Terminal_Hide,
		Wire::Terminal_Send_Text,
		Wire::Terminal_Show,
		Wire::Local_PTY_Acknowledge_Data_Event,
		Wire::Local_PTY_Get_Profiles,
		Wire::Local_PTY_Get_Terminal_Layout_Info,
		Wire::Local_PTY_Start,
		Wire::Local_PTY_Set_Active,
		Wire::Local_PTY_Set_CWD,
		Wire::Local_PTY_Set_Interacted,
		Wire::Local_PTY_Set_Shell_Integration_Active,
		Wire::Local_PTY_Update_Property,
		Wire::Local_PTY_Shell_Execution_Start,
		Wire::Local_PTY_Shell_Execution_End,
		Wire::Local_PTY_Free_Port_Kill_Process,
		Wire::Local_PTY_Revive_Terminal_Processes,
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
