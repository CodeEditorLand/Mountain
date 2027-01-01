//! # WindowDialogs::Dialog::ShowMessage::ActionHandle: selected action handle

/// Maps a selected action title to the numeric handle the extension host
/// expects.
///
/// The ext host sends `handle` numbers on object actions; plain string actions
/// use their position in `Items` (the order the buttons were offered). Returns
/// `None` when `Selected` matches no action, which callers answer with `null`
/// (the ext host turns that into `undefined`).
pub(crate) fn Fn(Items: &[Value], Selected: &str) -> Option<u64> {
	let Index = Items.iter().position(|Item| {
		match Item {
			Value::String(Title) => Title == Selected,

			Value::Object(Object) => {
				Object.get("title").and_then(Value::as_str) == Some(Selected)
			},

			_ => false,
		}
	})?;

	Some(
		Items[Index]
			.get("handle")
			.and_then(Value::as_u64)
			.unwrap_or(Index as u64),
	)
}

use serde_json::Value;
