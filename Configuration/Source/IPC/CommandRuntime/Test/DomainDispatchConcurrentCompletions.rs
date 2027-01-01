//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDispatchConcurrentCompletions: concurrent dispatch through the bounded proactor

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};
		use Store::Foundation::Vocabulary::IPC as Wire;

		use super::super::Dispatch;

		let LogArgs = [json!({ "n": 1 })];

		let (A, B, C, D) = tokio::join!(
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::Configuration_On_Did_Change,
				&[]
			),
			Dispatch::Try::Fn::<Slice::Domain>(Wire::Storage_Close, &[]),
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::Search_On_Did_Change_Result,
				&[]
			),
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::Storage_Log_Storage,
				&LogArgs
			),
		);

		assert_eq!(A, Some(Ok(Value::Null)));

		assert_eq!(B, Some(Ok(Value::Null)));

		assert_eq!(C, Some(Ok(Value::Null)));

		assert_eq!(D, Some(Ok(Value::Null)));
	});
}

use crate::IPC::CommandRuntime::Slice;
