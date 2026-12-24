//! # LibraryMountain::ApplicationState::DTO::Surface::OutputChannelStateDTO::Create: Create

impl Struct {
	/// Creates a new `Struct` with validation.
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
}

use serde::Deserialize;
use serde::Serialize;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Struct;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Support::MaxChannelNameLength::Const as MaxChannelNameLength;
use crate::ApplicationState::DTO::Surface::OutputChannelStateDTO::Support::MaxLanguageIDLength::Const as MaxLanguageIDLength;
