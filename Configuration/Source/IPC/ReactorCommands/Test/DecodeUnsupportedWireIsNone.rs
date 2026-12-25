//! # LibraryMountain::IPC::ReactorCommands::Test::DecodeUnsupportedWireIsNone: unsupported wires fall through

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;

		use super::super::{Decode, Dispatch};

		// Runtime-context and overloaded wires stay on the default dispatcher.
		for Wire in [
			"file:write",
			"file:read",
			"file:delete",
			"file:rename",
			"file:move",
			"file:mkdir",
			"file:copy",
			"file:cloneFile",
			"file:readBinary",
			"file:writeBinary",
			"file:renameFileAtomic",
		] {
			assert!(
				Decode::Fn::Fn(Wire, &[json!("/tmp/x"), json!("body")])
					.unwrap()
					.is_none(),
				"{Wire} must not decode in ReactorCommands"
			);

			assert!(
				Dispatch::Try::Fn(Wire, &[json!("/tmp/x"), json!("body")])
					.await
					.is_none(),
				"{Wire} must stay on the default dispatcher"
			);
		}

		// Numeric-fd overloads are never intercepted.
		assert!(Decode::Fn::Fn("file:read", &[json!(3)]).unwrap().is_none());

		assert!(
			Decode::Fn::Fn("file:write", &[json!(3), json!("bytes")])
				.unwrap()
				.is_none()
		);

		assert!(Decode::Fn::Fn("", &[]).unwrap().is_none());

		assert!(Dispatch::Try::Fn("logger:log", &[]).await.is_none());
	});
}
