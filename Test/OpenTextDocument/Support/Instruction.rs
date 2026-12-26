//! # LibraryMountain::Test::OpenTextDocument::Support::Instruction: expected relay instruction

/// The expected relay instruction for `URI`.
pub fn Fn(URI:&str) -> String {

	serde_json::json!({ "event":EVENT, "payload":{ "uri":URI } }).to_string()
}

use LibraryMountain::VSCodeAPI::workspace::openTextDocument::Contract::EVENT::Const as EVENT;
