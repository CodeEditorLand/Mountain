//! # LibraryMountain::Environment::Language::LocalizationProvider::RegisteredLocales: collects the locale identifiers known from the bundle registry

/// Collects the locale identifiers known from the bundle registry.
pub(crate) fn Fn(State: &ServiceState) -> Vec<String> {
	let mut Locales = Vec::new();

	for Key in State.LocalizationBundles.Keys() {
		let Segment = Key.rsplit('/').next().unwrap_or("").to_string();

		if Segment.is_empty() || Segment == "default" {
			continue;
		}

		if !Segment.chars().all(|Character| {
			Character.is_ascii_alphanumeric()
				|| Character == '-'
				|| Character == '_'
		}) {
			continue;
		}

		if !Locales.contains(&Segment) {
			Locales.push(Segment);
		}
	}

	Locales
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
