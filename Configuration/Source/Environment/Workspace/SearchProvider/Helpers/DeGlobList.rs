//! # LibraryMountain::Environment::Workspace::SearchProvider::Helpers::DeGlobList: deserialises a JSON field sent as either a single glob string (`"**/*.ts"`) or an array of strings (`["**/*.ts"]`)

/// Deserialises a JSON field sent as either a single glob string (`"**/*.ts"`)
/// or an array of strings (`["**/*.ts"]`).
///
/// Returns `None` when the field is absent, null, empty, or an empty array;
/// non-string array entries are dropped.
///
/// # Errors
///
/// Returns a deserialisation error when the value is present but is neither
/// a string nor an array.
pub(crate) fn Fn<'de, D>(
	Deserializer: D,
) -> Result<Option<Vec<String>>, D::Error>
where
	D: serde::Deserializer<'de>, {
	use serde::de::Error as _;
	use serde_json::Value;

	match Option::<Value>::deserialize(Deserializer)? {
		None | Some(Value::Null) => Ok(None),

		Some(Value::String(S)) if !S.is_empty() => Ok(Some(vec![S])),

		Some(Value::String(_)) => Ok(None),

		Some(Value::Array(Arr)) => {
			let Strs = Arr
				.into_iter()
				.filter_map(|I| I.as_str().map(str::to_owned))
				.filter(|S| !S.is_empty())
				.collect::<Vec<_>>();

			Ok(if Strs.is_empty() { None } else { Some(Strs) })
		},

		Some(Other) => {
			Err(D::Error::custom(format!(
				"expected string or string[]; got {}",
				Other
			)))
		},
	}
}

use std::{
	io,
	path::PathBuf,
	sync::{Arc, Mutex},
};

use Common::{
	Error::Common as Error_Common,
	Search,
	Search::WorkbenchSearch as _,
};
use async_trait::async_trait;
use globset::{Glob, GlobMatcher};
use grep_matcher::{Captures as _, Matcher};
use grep_regex::{RegexMatcher, RegexMatcherBuilder};
use grep_searcher::{
	Searcher,
	SearcherBuilder,
	Sink,
	SinkContext,
	SinkFinish,
	SinkMatch,
};
use ignore::WalkBuilder;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::Emitter;

use super::super::super::super::{
	MountainEnvironment::MountainEnvironment,
	Utility,
};
use crate::dev_log;
