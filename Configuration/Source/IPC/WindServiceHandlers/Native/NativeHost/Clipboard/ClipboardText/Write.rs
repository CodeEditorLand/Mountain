//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardText::Write::Fn: Write

/// Writes argument 0 as clipboard text and acks `Reason`.
pub async fn Fn(
	Arguments: Vec<Value>,

	Reason: &'static str,
) -> Result<Value, String> {
	let Text = M!(Arguments |> Key(0) |> Texted |> Or("") |> Genic);

	let _ = crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Write_Text(&Text);

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(Reason),
	)
}

use serde_json::{Value, json};
