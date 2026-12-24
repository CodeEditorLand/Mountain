//! # LibraryMountain::Command::Bootstrap::Commands::PickWorkspaceFolder::PickWorkspaceFolderOptions: quick-pick options extraction
//!
//! ## Contract
//!
//! - `Fn(&Value) -> Value`: extracts the quick-pick options object from the
//!   nested command argument, unwrapping up to four arrays until an object is
//!   reached; returns `{}` when no object is found.
//!
//! ## Limits
//!
//! - Stops after four array unwraps and returns `{}` for deeper nesting.

/// Extracts the quick-pick options object from the nested command argument.
///
/// `extHostQuickOpen.showWorkspaceFolderPick` calls
/// `_workbench.pickWorkspaceFolder` with `[options]`, and the MainThread
/// positional shape can wrap that once more, so unwrap arrays until an object
/// is reached.
pub(in crate::Command::Bootstrap) fn Fn(
	Argument:&Value,
) -> Value {
	let mut Current = Argument;

	for _ in 0..4 {
		match Current {
			Value::Array(Items) => {
				match Items.first() {
					Some(Next) => Current = Next,

					None => return json!({}),
				}
			},

			Value::Object(_) => return Current.clone(),

			_ => return json!({}),
		}
	}

	match Current {
		Value::Object(_) => Current.clone(),

		_ => json!({}),
	}
}

use serde_json::{Value, json};
