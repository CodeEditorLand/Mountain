//! # LibraryMountain::IPC::CommandRuntime::Test::FileDecodeUnsupportedWireIsNone: unsupported wires fall through

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;

		use super::super::{Decode, Dispatch};

		// Overloaded, managed-binary and overwrite-aware wires stay on the
		// default dispatcher.
		for Wire in [
			"file:write",
			"file:read",
			"file:readBinary",
			"file:writeBinary",
			"file:renameFileAtomic",
			"file:open",
			"file:close",
		] {
			assert!(
				Decode::Fn::Fn::<Slice::File>(
					Wire,
					&[json!("/tmp/x"), json!("body")]
				)
				.unwrap()
				.is_none(),
				"{Wire} must not decode in ReactorCommands"
			);

			assert!(
				Dispatch::Try::Fn::<Slice::File>(
					Wire,
					&[json!("/tmp/x"), json!("body")]
				)
				.await
				.is_none(),
				"{Wire} must stay on the default dispatcher"
			);
		}

		// Numeric-fd overloads are never intercepted.
		assert!(
			Decode::Fn::Fn::<Slice::File>("file:read", &[json!(3)])
				.unwrap()
				.is_none()
		);

		assert!(
			Decode::Fn::Fn::<Slice::File>(
				"file:write",
				&[json!(3), json!("bytes")]
			)
			.unwrap()
			.is_none()
		);

		assert!(Decode::Fn::Fn::<Slice::File>("", &[]).unwrap().is_none());

		assert!(
			Dispatch::Try::Fn::<Slice::File>("logger:log", &[]).await.is_none()
		);
	});
}

use crate::IPC::CommandRuntime::Slice;
