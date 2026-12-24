//! # LibraryMountain::Environment::Language::LocalizationProvider::ReadExtensionBundle: fn

use Common::{
	Environment::Values::Trait as _,
	Error::Common as Error_Common,
	ExtensionManagement::Trait as _,
	Localization,
};
use async_trait::async_trait;
use serde_json::{Value, json};
use url::Url;
use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};
use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::Struct as ServiceState;
use super::ExtensionLocation;

/// Reads the `l10n` bundle file for `ExtensionID` in `Locale`, preferring the
/// locale-specific file and falling back to the default bundle.
pub(crate) async fn Fn(
	Environment:&MountainEnvironment,

	ExtensionID:&str,

	Locale:&str,
) -> Result<Option<Value>, Error_Common::Enum> {
	let Extension =
		match Environment.GetExtension(ExtensionID.to_string()).await {
			Ok(Some(Extension)) => Extension,

			Ok(None) => return Ok(None),

			Err(Error) => return Err(Error),
		};

	let Location = ExtensionLocation::Fn(&Extension);

	if Location.is_empty() {
		return Ok(None);
	}

	let Directory =
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Location)
			.join("l10n");

	let Candidates = [
		Directory.join(format!("bundle.l10n.{}.json", Locale)),
		Directory.join("bundle.l10n.json"),
	];

	for Path in Candidates {
		if !Path.is_file() {
			continue;
		}

		let Text = match std::fs::read_to_string(&Path) {
			Ok(Text) => Text,

			Err(Error) => {
				crate::dev_log!(
					"l10n",
					"warn: [LocalizationProvider] cannot read {}: {}",
					Path.display(),
					Error
				);

				continue;
			},
		};

		let Parsed = serde_json::from_str::<Value>(&Text).map_err(|Error| {
			Error_Common::Enum::SerializationError {
				Description:format!(
					"Localization bundle '{}': {}",
					Path.display(),
					Error
				),
			}
		})?;

		return Ok(Some(Parsed));
	}

	Ok(None)
}
