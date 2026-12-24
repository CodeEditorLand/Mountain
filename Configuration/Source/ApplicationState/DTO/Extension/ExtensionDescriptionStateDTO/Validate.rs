//! # LibraryMountain::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Validate: Validate

use serde::Deserialize;
use serde::Serialize;
use serde_json::Value;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Struct;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Support::MaxExtensionNameLength::Const as MaxExtensionNameLength;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Support::MaxVersionLength::Const as MaxVersionLength;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Support::MaxPublisherLength::Const as MaxPublisherLength;
use crate::ApplicationState::DTO::Extension::ExtensionDescriptionStateDTO::Support::MaxActivationEvents::Const as MaxActivationEvents;

impl Struct {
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
