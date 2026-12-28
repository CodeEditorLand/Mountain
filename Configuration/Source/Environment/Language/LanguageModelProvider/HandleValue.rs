//! # LibraryMountain::Environment::Language::LanguageModelProvider::HandleValue: fn

/// Converts a stored provider handle key into the numeric handle the vanilla
/// ext-host maps expect, keeping the raw text when it is not numeric.
pub(crate) fn Fn(Text:&str) -> Value {

	match Text.parse::<u64>() {
		Ok(Number) => json!(Number),

		Err(_) => json!(Text),
	}
}

use std::sync::Arc;

use async_trait::async_trait;

use serde_json::{Value, json};

use tauri::Manager;

use url::Url;

use uuid::Uuid;

use Common::{
	Error::Common as Error_Common,
	LanguageModel,
	LanguageModel::DTO,
};

use super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::State::FeatureState::Runtime::MainThreadFeatures::Features::LanguageModelState::Struct as LanguageModelState,
	RunTime::ApplicationRunTime::Struct as ApplicationRunTime,
};
