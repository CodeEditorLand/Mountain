//! # LibraryMountain::Environment::Language::LanguageModelProvider::IsURIIgnored: fn

/// Returns whether `URI` is ignored by any registered ignored-file entry.
pub(crate) fn Fn(State:&LanguageModelState, URI:&Url) -> bool {

	let URIText = URI.as_str();

	let Path = URI.path();

	for Entry in State.FileIgnoreProviders.Values() {
		if Entry.get("ignoreAll").and_then(Value::as_bool).unwrap_or(false) {
			return true;
		}

		for Field in ["uris", "ignoredUris", "files"] {
			for Candidate in StringEntries::Fn(&Entry, Field) {
				if Candidate == URIText || Candidate == Path {
					return true;
				}
			}
		}

		for Field in ["prefixes", "paths"] {
			for Candidate in StringEntries::Fn(&Entry, Field) {
				if URIText.starts_with(&Candidate)

					|| Path.starts_with(&Candidate)

				{
					return true;
				}
			}
		}

		for Field in ["extensions", "suffixes"] {
			for Candidate in StringEntries::Fn(&Entry, Field) {
				if Path.ends_with(&Candidate) {
					return true;
				}
			}
		}

		let Patterns:Vec<String> = ["patterns", "globs"]
			.into_iter()
			.flat_map(|Field| StringEntries::Fn(&Entry, Field))
			.collect();

		for Pattern in Patterns {
			if PatternMatches::Fn(&Pattern, Path)

				|| PatternMatches::Fn(&Pattern, URIText)

			{
				return true;
			}
		}
	}

	false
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

use super::PatternMatches;

use super::StringEntries;
