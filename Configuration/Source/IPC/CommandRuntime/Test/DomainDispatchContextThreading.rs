//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDispatchContextThreading: detached context matches plan dispatch

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};
		use Store::Foundation::Vocabulary::IPC as Wire;

		use super::super::{Dispatch, ExecutionContext, Plan as CommandPlan};

		let Context = ExecutionContext::Struct::Detached();

		assert!(Context.RunTime().is_none());

		assert!(Context.ApplicationHandle().is_none());

		let Plan = CommandPlan::Current::Fn::<Slice::Domain>();

		let Cases: [(&str, Vec<Value>); 4] = [
			(Wire::IPC::Configuration::On_Did_Change::Const, Vec::new()),
			(Wire::IPC::Storage::Close::Const, Vec::new()),
			(Wire::IPC::Search::Clear_Cache::Const, Vec::new()),
			(Wire::IPC::Storage::Log_Storage::Const, vec![json!({ "a": 1 })]),
		];

		for (WireName, Arguments) in Cases {
			let WithContext = Dispatch::TryWithContext::Fn::<Slice::Domain>(
				WireName, &Arguments, Plan, &Context,
			)
			.await;

			assert_eq!(
				WithContext,
				Dispatch::TryWithPlan::Fn::<Slice::Domain>(
					WireName, &Arguments, Plan
				)
				.await,
				"{WireName} context-free dispatch matches plan dispatch"
			);

			assert_eq!(WithContext, Some(Ok(Value::Null)));

			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(WireName, &Arguments).await,
				WithContext,
				"{WireName} default entry matches context dispatch"
			);
		}
	});
}

use crate::IPC::CommandRuntime::Slice;