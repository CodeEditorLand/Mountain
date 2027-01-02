//! # LibraryMountain::IPC::CommandRuntime::Test::DomainDispatchAcksMatchHandlers: ack parity

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::{Value, json};
		use Store::Foundation::{
			Discard::{Ack, Reason},
			Vocabulary::IPC as Wire,
		};

		use super::super::Dispatch;

		let NullAck = |ReasonText: &'static str| {
			Ack::Fn(Reason::DiscardReasonRow::New(ReasonText))
		};

		for (WireName, ReasonText) in [
			(
				Wire::Configuration::On_Did_Change::Const,
				"Configuration:EventAck",
			),
			(Wire::Storage::Close::Const, "Storage:Closed"),
			(Wire::Storage::Log_Storage::Const, "Storage:EventAck"),
			(Wire::Storage::On_Did_Change_Items::Const, "Storage:EventAck"),
			(Wire::Search::Clear_Cache::Const, "Search:CacheCleared"),
			(Wire::Search::On_Did_Change_Result::Const, "Search:EventAck"),
		] {
			let Expected = NullAck(ReasonText);

			assert_eq!(Expected, Ok(Value::Null));

			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(WireName, &[]).await,
				Some(Expected.clone()),
				"{WireName} with no arguments"
			);

			assert_eq!(
				Dispatch::Try::Fn::<Slice::Domain>(
					WireName,
					&[json!({ "payload": 1 }), json!("ignored")]
				)
				.await,
				Some(Expected),
				"{WireName} ignores positional arguments"
			);
		}

		// The configuration router and the fast path use different static
		// reasons for the same typed null acknowledgement.
		assert_eq!(
			Ack::Fn(Reason::DiscardReasonRow::New("Configuration:Router")),
			Ok(Value::Null)
		);

		// search:clearCache clears the shared cache through the same function
		// the native router calls and still acknowledges null.
		crate::Environment::Workspace::WorkspaceProvider::Cache::ClearFindFilesCache::Fn();

		assert_eq!(
			Dispatch::Try::Fn::<Slice::Domain>(
				Wire::Search::Clear_Cache::Const,
				&[]
			)
			.await,
			Some(Ok(Value::Null))
		);
	});
}

use crate::IPC::CommandRuntime::Slice;
