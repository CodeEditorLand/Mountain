//! Wire method: `nativeHost:writeClipboardFindText`.

use FactoryMacro::T;
use serde_json::Value;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Text = T!(Texted(Arguments, 0, "")).to_string();

	match arboard::Clipboard::new() {
		Ok(mut Cb) => {
			let _ = Cb.set_text(Text);
		},

		Err(_) => {},
	}

	Ok(Value::Null)
}
