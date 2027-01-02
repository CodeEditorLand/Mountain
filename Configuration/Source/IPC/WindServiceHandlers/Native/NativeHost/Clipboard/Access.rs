//! # LibraryMountain::IPC::WindServiceHandlers::Native::NativeHost::Clipboard::Access: the single clipboard owner
//!
//! ## Contract
//!
//! - `Read_Text() -> Result<String, String>`: opens the platform clipboard
//!   through `arboard` and returns its text; an open failure is `Clipboard
//!   unavailable: <error>` and a read failure is `Clipboard read failed:
//!   <error>`.
//! - `Read_Text_Or_Empty() -> String`: `Read_Text` with any failure collapsed
//!   to `""`.
//! - `Write_Text(Text) -> Result<(), String>`: writes text; an open failure is
//!   `Clipboard unavailable: <error>` and a write failure is `Clipboard write
//!   failed: <error>`.
//! - `Read_Image() -> Result<(usize, usize, Vec<u8>), String>`: reads RGBA8
//!   pixels as `(width, height, bytes)`; an open failure is `Clipboard
//!   unavailable: <error>` and a read failure is `Clipboard image read failed:
//!   <error>`.
//! - `Write_Image(Width, Height, Bytes) -> Result<(), String>`: writes RGBA8
//!   pixels as an image.
//! - `Has_Content() -> bool`: on Windows probes the standard clipboard formats
//!   through `IsClipboardFormatAvailable` (`CF_TEXT`, `CF_BITMAP`, `CF_DIB`,
//!   `CF_UNICODETEXT`, `CF_HDROP`, `CF_DIBV5`); every host then falls back to
//!   `arboard` (`get_text` non-empty or `get_image`).
//! - One owner for every `arboard` clipboard call in Mountain: the clipboard
//!   handlers, `Environment::Core::EnvironmentProvider::GetClipboard` and the
//!   Track clipboard/authentication effects read and write through these
//!   functions; no other module opens `arboard::Clipboard` directly.
//!
//! ## Limits
//!
//! - Text, find-text and buffer formats all share the general clipboard; there
//!   is no macOS find pasteboard or custom clipboard format.
//! - `Has_Content` recognises text, image and file-drop formats only; an empty
//!   clipboard and an unopenable clipboard both report `false`.
//! - Image functions carry RGBA8 width, height and bytes only.

/// Opens the platform clipboard or reports why it is unavailable.
fn Open() -> Result<arboard::Clipboard, String> {
	arboard::Clipboard::new()
		.map_err(|Error| format!("Clipboard unavailable: {}", Error))
}

/// Reads the clipboard text, reporting open or read failures.
pub fn Read_Text() -> Result<String, String> {
	let mut Clipboard = Open()?;

	Clipboard
		.get_text()
		.map_err(|Error| format!("Clipboard read failed: {}", Error))
}

/// Returns the clipboard text, or `""` when the clipboard is unavailable or
/// holds no text.
pub fn Read_Text_Or_Empty() -> String { Read_Text().unwrap_or_default() }

/// Writes text to the clipboard, reporting open or write failures.
pub fn Write_Text(Text: &str) -> Result<(), String> {
	let mut Clipboard = Open()?;

	Clipboard
		.set_text(Text.to_string())
		.map_err(|Error| format!("Clipboard write failed: {}", Error))
}

/// Reads the clipboard image as `(width, height, rgba8)`.
pub fn Read_Image() -> Result<(usize, usize, Vec<u8>), String> {
	let mut Clipboard = Open()?;

	let Image = Clipboard
		.get_image()
		.map_err(|Error| format!("Clipboard image read failed: {}", Error))?;

	Ok((Image.width, Image.height, Image.bytes.into_owned()))
}

/// Writes RGBA8 pixels to the clipboard as an image.
pub fn Write_Image(
	Width: usize,

	Height: usize,

	Bytes: Vec<u8>,
) -> Result<(), String> {
	let mut Clipboard = Open()?;

	Clipboard
		.set_image(arboard::ImageData {
			bytes: Cow::Owned(Bytes),

			height: Height,

			width: Width,
		})
		.map_err(|Error| format!("Clipboard image write failed: {}", Error))
}

/// Reports whether the clipboard holds text or an image.
pub fn Has_Content() -> bool {
	#[cfg(target_os = "windows")]
	{
		#[link(name = "user32")]
		unsafe extern "system" {
			fn IsClipboardFormatAvailable(format: u32) -> i32;
		}

		// CF_TEXT=1, CF_BITMAP=2, CF_DIB=8, CF_UNICODETEXT=13, CF_HDROP=15,
		// CF_DIBV5=17.
		const Formats: [u32; 6] = [1, 2, 8, 13, 15, 17];

		let Available = unsafe {
			Formats
				.iter()
				.any(|Format| IsClipboardFormatAvailable(*Format) != 0)
		};

		if Available {
			return true;
		}
	}

	match Open() {
		Ok(mut Clipboard) => {
			let HasText =
				Clipboard.get_text().is_ok_and(|Text| !Text.is_empty());

			let HasImage = !HasText && Clipboard.get_image().is_ok();

			HasText || HasImage
		},

		Err(_) => false,
	}
}

use std::borrow::Cow;
