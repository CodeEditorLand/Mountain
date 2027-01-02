//! # LibraryMountain::Environment::Workspace::FileSystemProvider::Bridge::Request::RequireWritable: refuses a mutating call against a read-only provider

/// Refuses a mutating call against a read-only provider.
pub(crate) fn Fn(Registration: &Registration) -> Result<(), String> {
	match Registration.ReadOnly {
		true => {
			let Base = format!(
				"File system provider for scheme '{}' is read-only",
				Registration.Scheme
			);

			Err(
				match match Registration.ReadOnlyMessage.as_ref() {
					Some(Value::String(Text)) if !Text.is_empty() => {
						Some(Text.as_str())
					},

					Some(Message) => {
						Message
							.get("value")
							.and_then(Value::as_str)
							.filter(|Text| !Text.is_empty())
					},

					None => None,
				} {
					Some(Text) => format!("{}: {}", Base, Text),

					None => Base,
				},
			)
		},

		false => Ok(()),
	}
}

use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use Common::FileSystem::DTO::{Stat, Type};

use super::super::super::Registry::{self, Registration};
