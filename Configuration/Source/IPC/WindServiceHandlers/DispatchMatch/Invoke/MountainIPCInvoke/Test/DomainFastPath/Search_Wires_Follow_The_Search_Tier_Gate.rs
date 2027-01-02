#[test]
pub fn Fn() {
	for SearchWire in
		[Wire::IPC::Search::Clear_Cache::Const, Wire::IPC::Search::On_Did_Change_Result::Const]
	{
		assert!(Applies::Fn(SearchWire, Native::Const));

		assert!(Applies::Fn(
			SearchWire,
			Tier::Struct {
				StorageToNode: true,
				TerminalToNode: true,
				OutputToNode: true,
				DebugToNode: true,
				GitToNode: true,
				..Native::Const
			}
		));

		assert!(!Applies::Fn(
			SearchWire,
			Tier::Struct { SearchToNode: true, ..Native::Const }
		));
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	Tier,
};

use super::super::Support::Native;