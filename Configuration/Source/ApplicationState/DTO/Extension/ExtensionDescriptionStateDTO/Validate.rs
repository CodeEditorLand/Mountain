//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Validate: Validate

impl ExtensionExtensionDescriptionStateDTO {

	/// Validates the extension description data.
	///
	/// # Errors
	///
	/// Returns an error when the name exceeds 128 bytes, the version or
	/// publisher exceeds 64 bytes, or more than 100 activation events are set.
	pub fn Validate(&self) -> Result<(), String> {
		// Validate Name length
		if self.Name.len() > MaxExtensionNameLength {
			return Err(format!(
				"Extension name exceeds maximum length of {} bytes",

				MaxExtensionNameLength
			));
		}

		// Validate Version length
		if self.Version.len() > MaxVersionLength {
			return Err(format!(
				"Version string exceeds maximum length of {} bytes",

				MaxVersionLength
			));
		}

		// Validate Publisher length
		if self.Publisher.len() > MaxPublisherLength {
			return Err(format!(
				"Publisher exceeds maximum length of {} bytes",

				MaxPublisherLength
			));
		}

		// Validate ActivationEvents count
		match &self.ActivationEvents {
			Some(Events) => {
				if Events.len() > MaxActivationEvents {
					return Err(format!(
						"Activation events exceed maximum count of {}",

						MaxActivationEvents
					));
				}
			},

			None => {},
		}

		Ok(())
	}
}

use serde::{Deserialize, Serialize};

use serde_json::Value;

use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::{
	ExtensionExtensionDescriptionStateDTO,
	Support::{
		MaxActivationEvents::Const as MaxActivationEvents,
		MaxExtensionNameLength::Const as MaxExtensionNameLength,
		MaxPublisherLength::Const as MaxPublisherLength,
		MaxVersionLength::Const as MaxVersionLength,
	},
};
