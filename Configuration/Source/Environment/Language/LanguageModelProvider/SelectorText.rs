//! # LibraryMountain::Environment::Language::LanguageModelProvider::SelectorText: fn

/// Extracts a vendor/id/family selector value.
pub(crate) fn Fn(Selector:&Value, Key:&str) -> String {

	Selector.get(Key).and_then(Value::as_str).unwrap_or("").to_string()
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
