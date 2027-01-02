//! # LibraryMountain::Environment::Runtime::TerminalProvider::Contract::ImplTerminalProvider::Test::FanoutPayloadShapesAreUnchanged: fan-out payload shapes stay unchanged

/// Invalid UTF-8 is replaced lossily and both fan-out payload shapes keep their JSON layout.
#[test]
fn FanoutPayloadShapesAreUnchanged() {
	// Invalid UTF-8 goes through the same lossy replacement as before.
	let Chunk = [b'a', 0xFF, b'b'];

	let DataString = String::from_utf8_lossy(&Chunk);

	assert_eq!(DataString, "a\u{fffd}b");

	assert_eq!(
		serde_json::to_value(
			TerminalDataEvent::ImplTerminalProviderTerminalDataEvent {
				data: DataString.as_ref(),
				id: 7
			}
		)
		.unwrap(),
		json!({ "data": "a\u{fffd}b", "id": 7 })
	);

	assert_eq!(
		TerminalProcessDataPayload::Fn(7, DataString),
		json!([7, "a\u{fffd}b"])
	);
}

use serde_json::json;

use super::super::{TerminalDataEvent, TerminalProcessDataPayload};
