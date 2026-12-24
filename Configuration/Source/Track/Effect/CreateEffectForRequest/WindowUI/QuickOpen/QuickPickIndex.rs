//! # LibraryMountain::Track::Effect::CreateEffectForRequest::WindowUI::QuickOpen::QuickPickIndex: quick-pick selection index
//!
//! ## Contract
//!
//! - `Fn(&[Value], &Value) -> Option<usize>`: finds the index of a selected
//!   quick-pick item in `Items` by label.

/// Finds the index of a selected quick-pick item in `Items` by label.
pub fn Fn(Items:&[Value], Selected:&Value) -> Option<usize> {
	let Label = Selected.get("label").and_then(Value::as_str);

	Items.iter().position(|Item| {
		let ItemLabel =
			Item.get("label").and_then(Value::as_str).or_else(|| Item.as_str());

		match (ItemLabel, Label) {
			(Some(A), Some(B)) => A == B,

			_ => Item == Selected,
		}
	})
}

use serde_json::Value;
