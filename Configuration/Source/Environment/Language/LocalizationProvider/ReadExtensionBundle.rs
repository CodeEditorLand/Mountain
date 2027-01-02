//! # LibraryMountain::Environment::Language::LocalizationProvider::ReadExtensionBundle: reads the `l10n` bundle file for `ExtensionID` in `Locale`, preferring the locale-specific file and falling back to the default bundle

/// Reads the `l10n` bundle file for `ExtensionID` in `Locale`, preferring the
/// locale-specific file and falling back to the default bundle.
pub(crate) async fn Fn(
	Environment: &MountainEnvironment,

	ExtensionID: &str,

	Locale: &str,
) -> Result<Option<Value>, Error_Common::ErrorCommon> {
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

	let ExtensionPath =
		crate::VSCode::base::common::uri::URI::file::ToPath::Fn(&Location);

	for Path in Common::Localization::Resolver::Localization_Bundle_Paths(
		&ExtensionPath,
		Locale,
	) {
		if !Path.is_file() {
			continue;
		}

		return Ok(Some(
			serde_json::from_str::<Value>(
				&(match std::fs::read_to_string(&Path) {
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
				}),
			)
			.map_err(|Error| {
				Error_Common::ErrorCommon::SerializationError {
					Description: format!(
						"Localization bundle '{}': {}",
						Path.display(),
						Error
					),
				}
			})?,
		));
	}

	Ok(None)
}

use Common::{
	Environment::Values::EnvironmentValues as _,
	Error::Common as Error_Common,
	ExtensionManagement::ContractExtensionManagement as _,
	Localization,
};

use async_trait::async_trait;

use serde_json::{Value, json};

use url::Url;

use super::super::super::MountainEnvironment::{MountainEnvironment, SubscriptionProvider};

use crate::ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::ServiceState::FeaturesServiceState as ServiceState;

use super::ExtensionLocation;
