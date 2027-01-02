#[test]
pub fn Fn() {
	// Tasks is owned by the stock TypeScript/Node service
	// (FeatureCore TierGate::External); Mountain keeps no native Tasks
	// fallback, so no tier mask admits a tasks wire.
	for TasksWire in [
		Wire::Tasks_Execute_Task,
		Wire::Tasks_Get_Task_Execution,
		Wire::Tasks_Get_Tasks,
		"tasks:fetchTasks",
		"tasks:taskExecutions",
		"tasks.registerTaskProvider",
		"tasks.unregisterTaskProvider",
	] {
		assert_eq!(
			FamilyTierOf::Fn(TasksWire),
			Some(FamilyTier::Enum::Tasks),
			"{TasksWire} is classified as the stock-owned Tasks family"
		);

		for Mask in 0..128u8 {
			assert!(
				!Applies::Fn(TasksWire, TierForMask::Fn(Mask)),
				"{TasksWire} must always forward to Cocoon under mask {Mask}"
			);
		}
	}
}

use Store::Foundation::Vocabulary::IPC as Wire;

use super::super::super::DomainFastPath::{
	Applies,
	FamilyTier,
	FamilyTierOf,
};

use super::super::Support::TierForMask;
