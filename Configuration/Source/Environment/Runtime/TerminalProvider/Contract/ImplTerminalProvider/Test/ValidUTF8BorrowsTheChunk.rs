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
