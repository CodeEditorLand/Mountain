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
				Wire::Configuration::On_Did_Change::Const,
				&[]
			),
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::Storage::Close::Const,
				&[]
			),
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::Search::On_Did_Change_Result::Const,
				&[]
			),
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::Storage::Log_Storage::Const,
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
