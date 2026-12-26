//! # LibraryMountain::IPC::ReactorDomainCommands::Test::DispatchContextThreading: detached context matches plan dispatch

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};
		use Store::Foundation::Vocabulary::IPC as Wire;

		use super::super::{Dispatch, ExecutionContext, Plan as CommandPlan};

		let Context = ExecutionContext::Struct::Detached();

		assert!(Context.RunTime().is_none());

		assert!(Context.ApplicationHandle().is_none());

		let Plan = CommandPlan::Current::Fn();

		let Cases:[(&str, Vec<Value>); 4] = [
			(Wire::Configuration_On_Did_Change, Vec::new()),
			(Wire::Storage_Close, Vec::new()),
			(Wire::Search_Clear_Cache, Vec::new()),
			(Wire::Storage_Log_Storage, vec![json!({ "a": 1 })]),
		];

		for (WireName, Arguments) in Cases {
			let WithContext = Dispatch::TryWithContext::Fn(
				WireName, &Arguments, Plan, &Context,
			)
			.await;

			let WithPlan =
				Dispatch::TryWithPlan::Fn(WireName, &Arguments, Plan).await;

			assert_eq!(
				WithContext, WithPlan,
				"{WireName} context-free dispatch matches plan dispatch"
			);

			assert_eq!(WithContext, Some(Ok(Value::Null)));

			assert_eq!(
				Dispatch::Try::Fn(WireName, &Arguments).await,
				WithContext,
				"{WireName} default entry matches context dispatch"
			);
		}
	});
}
