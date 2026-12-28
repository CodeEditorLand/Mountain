//! # LibraryMountain::Environment::Language::LanguageModelProvider::RuntimeOf: fn

/// Returns the managed `ApplicationRunTime`, or `None` when it is absent.
pub(crate) fn Fn(
	Environment:&MountainEnvironment,
) -> Option<Arc<ApplicationRunTime>> {

	Environment
		.ApplicationHandle
		.try_state::<Arc<ApplicationRunTime>>()
		.map(|State| State.inner().clone())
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
