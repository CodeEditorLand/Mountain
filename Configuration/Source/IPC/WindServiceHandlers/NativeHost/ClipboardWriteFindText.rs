//! Wire method: `nativeHost:writeClipboardFindText`.

use serde_json::Value;

pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {
	let Text = M!(Texted(Arguments, 0, "")).to_string();

	match arboard::Clipboard::new() {
		Ok(mut Cb) => {
			let _ = Cb.set_text(Text);
		},

		Err(_) => {},
	}

	Ok(Value::Null)
}
