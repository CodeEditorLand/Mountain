//! Wire method: `nativeHost:writeClipboardFindText`.

use serde_json::Value;

use crate::IPC::WindServiceHandlers::Utilities::JSONValueHelpers::arg_string;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Text = arg_string(&Arguments, 0);

	match arboard::Clipboard::new() {
		Ok(mut Cb) => {
			let _ = Cb.set_text(Text);
		},

		Err(_) => {},
	}

	Ok(Value::Null)
}
