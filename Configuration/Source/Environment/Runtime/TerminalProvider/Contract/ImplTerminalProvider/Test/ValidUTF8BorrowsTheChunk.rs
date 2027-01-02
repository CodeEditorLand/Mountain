//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Test::ValidUTF8BorrowsTheChunk: valid UTF-8 borrows the original chunk

/// Valid UTF-8 input is borrowed without copying and both fan-out payload shapes keep their JSON layout.
#[test]
fn ValidUTF8BorrowsTheChunk() {
	let DataString = String::from_utf8_lossy(b"hello");

	assert!(matches!(DataString, std::borrow::Cow::Borrowed(_)));

	assert_eq!(
		serde_json::to_value(
			TerminalDataEvent::ImplTerminalProviderTerminalDataEvent {
				data: DataString.as_ref(),
				id: 42
			}
		)
		.unwrap(),
		json!({ "data": "hello", "id": 42 })
	);

	assert_eq!(
		TerminalProcessDataPayload::Fn(42, DataString),
		json!([42, "hello"])
	);
}

use serde_json::json;

use super::super::{TerminalDataEvent, TerminalProcessDataPayload};
