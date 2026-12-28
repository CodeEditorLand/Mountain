//! # LibraryMountain::Environment::Language::LanguageModelProvider::PatternMatches: fn

/// Matches `Candidate` against one glob `Pattern`; invalid patterns do not
/// match.
pub(crate) fn Fn(Pattern:&str, Candidate:&str) -> bool {

	match globset::Glob::new(Pattern) {
		Ok(Glob) => Glob.compile_matcher().is_match(Candidate),

		Err(_) => false,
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
