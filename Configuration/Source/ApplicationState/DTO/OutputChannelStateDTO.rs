//! # LibraryMountain::ApplicationState::DTO::OutputChannelStateDTO: output channel state
//!
//! ## Contract
//!
//! - `Create(<Name>, <LanguageIdentifier>) -> Result<OutputChannelStateDTO,
//!   String>`: creates an empty, hidden channel.
//! - `Append(<Content>) -> Result<(), String>`: appends while the buffer stays
//!   at or below 10,000,000 bytes.
//! - `Clear()`, `GetBufferSize() -> usize`, `GetFormattedBufferSize() ->
//!   String`, `SetVisibility(<IsVisible>)`: mutate and report channel state.
//! - `MUST` serialise camelCase fields and omit empty or unset values.
//! - Refuses a name or language identifier over 128 bytes and an append that
//!   would exceed 10,000,000 bytes (mechanism: `Result` with `String`).
//!
//! ## Limits
//!
//! - `FormatBytes` is a private helper; it reports powers of 1024 and has no
//!   `TB` unit.
//!
//! Implementation detail: `FormatBytes` is used only by
//! `GetFormattedBufferSize`.

use serde::{Deserialize, Serialize};

/// Maximum channel name length
const MaxChannelNameLength:usize = 128;

/// Maximum language identifier length
const MaxLanguageIDLength:usize = 128;

/// Maximum buffer size per channel (prevents memory exhaustion)
/// Set to 10MB to prevent unbounded memory growth from excessive output
/// accumulation.
const MaxBufferSize:usize = 10_000_000;

/// The complete state of a single output channel, including its buffered
/// content and visibility status.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct OutputChannelStateDTO {

	/// Channel display name
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Name:String,

	/// Language identifier for syntax highlighting
	#[serde(skip_serializing_if = "Option::is_none")]
	pub LanguageIdentifier:Option<String>,

	/// Buffered output content
	#[serde(skip_serializing_if = "String::is_empty")]
	pub Buffer:String,

	/// Whether the channel is currently visible in UI
	pub IsVisible:bool,
}

impl OutputChannelStateDTO {

	/// Creates a new `OutputChannelStateDTO` with validation.
	///
	/// # Errors
	///
	/// Returns an error when `Name` or `LanguageIdentifier` exceeds 128 bytes.
	pub fn Create(
		Name:&str,

		LanguageIdentifier:Option<String>,
	) -> Result<Self, String> {
		// Validate name length
		if Name.len() > MaxChannelNameLength {
			return Err(format!(
				"Channel name exceeds maximum length of {} bytes",

				MaxChannelNameLength
			));
		}

		// Validate language identifier length
		match &LanguageIdentifier {
			Some(LangID) => {
				if LangID.len() > MaxLanguageIDLength {
					return Err(format!(
						"Language identifier exceeds maximum length of {} \
						 bytes",
						MaxLanguageIDLength
					));
				}
			},

			None => {},
		}

		Ok(Self {
			Buffer:String::new(),
			IsVisible:false,
			LanguageIdentifier,
			Name:Name.to_string(),
		})
	}

	/// Appends content to the buffer with size validation.
	///
	/// # Errors
	///
	/// Returns an error when the append would exceed 10,000,000 bytes.
	pub fn Append(&mut self, Content:&str) -> Result<(), String> {
		if (self.Buffer.len() + Content.len()) > MaxBufferSize {
			return Err(format!(
				"Buffer would exceed maximum size of {} bytes",

				MaxBufferSize
			));
		}

		let mut Out = Hosted::Text::Builder::New();

		Out.Text(&self.Buffer);

		Out.Text(Content);

		self.Buffer = Out.Finish();

		Ok(())
	}

	/// Clears the buffer content.
	pub fn Clear(&mut self) { self.Buffer.clear(); }

	/// Returns the current buffer size in bytes.
	pub fn GetBufferSize(&self) -> usize { self.Buffer.len() }

	/// Returns the current buffer size as a human-readable string.
	pub fn GetFormattedBufferSize(&self) -> String {
		FormatBytes(self.Buffer.len())
	}

	/// Sets the visibility status.
	pub fn SetVisibility(&mut self, IsVisible:bool) {
		self.IsVisible = IsVisible;
	}
}

/// Formats a byte count into a human-readable string.
fn FormatBytes(Bytes:usize) -> String {

	const Units:&[&str] = &["B", "KB", "MB", "GB"];

	if Bytes == 0 {
		return "0 B".to_string();
	}

	let mut Size = Bytes as f64;

	let mut MutIndex = 0usize;

	while Size >= 1024.0 && MutIndex < Units.len() - 1 {
		Size /= 1024.0;

		MutIndex += 1;
	}

	format!("{:.2} {}", Size, Units[MutIndex])
}
