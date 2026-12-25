//! # LibraryMountain::IPC::ReactorCommands::Test::DecodeUnsupportedWireIsNone: unsupported wires fall through

#[test]
fn Fn() {
	super::Support::Run(async {
		use serde_json::json;

		use super::super::{Decode, Dispatch};

		assert!(
			Decode::Fn::Fn("file:writeFile", &[json!("/tmp/x")])
				.unwrap()
				.is_none()
		);

		assert!(
			Decode::Fn::Fn("file:read", &[json!("/tmp/x")]).unwrap().is_none()
		);

		assert!(Decode::Fn::Fn("", &[]).unwrap().is_none());

		assert!(
			Dispatch::Try::Fn("file:writeFile", &[json!("/tmp/x")])
				.await
				.is_none()
		);

		assert!(Dispatch::Try::Fn("logger:log", &[]).await.is_none());
	});
}
