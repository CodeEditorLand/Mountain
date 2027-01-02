//! # LibraryMountain::Environment::Language::LocalizationProvider::ExtensionLocation: reads the extension location out of a scanned extension record

/// Reads the extension location out of a scanned extension record.
pub(crate) fn Fn(Extension: &Value) -> String {
	Extension
		.get("ExtensionLocation")
		.or_else(|| Extension.get("extensionLocation"))
		.and_then(Value::as_str)
		.unwrap_or("")
		.to_string()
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
