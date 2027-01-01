//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::ClipboardWriteImage::Fn::Fn: clipboard image write

/// Decodes the PNG payload and writes it to the clipboard as an image.
pub async fn Fn(Arguments:Vec<Value>) -> Result<Value, String> {

	let Bytes = Bytes_From_Args(&Arguments);

	if Bytes.is_empty() {
		return Store::Foundation::Discard::Ack::Fn(
			Store::Foundation::Discard::Reason::DiscardReasonRow::New(
				"NativeHost:ClipboardWriteImage",
			),
		);
	}

	if let Some((Width, Height, RGBA)) =
		super::super::ClipboardPNG::Decode::Fn(&Bytes)

	{
		let _ = crate::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access::Write_Image(Width, Height, RGBA);
	}

	Store::Foundation::Discard::Ack::Fn(
		Store::Foundation::Discard::Reason::DiscardReasonRow::New(
			"NativeHost:ClipboardWriteImage",
		),
	)
}

use serde_json::Value;

use super::Bytes_From_Args::Fn as Bytes_From_Args;
