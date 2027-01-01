//! # WindowDialogs::Dialog::ShowOpenDialog::Flag_Of: boolean field reader

/// Reads a boolean field from `<Options>`.
pub(crate) fn Fn(Options: &Value, Key: &str) -> Option<bool> {
	Options.get(Key).and_then(Value::as_bool)
}

use serde_json::Value;
