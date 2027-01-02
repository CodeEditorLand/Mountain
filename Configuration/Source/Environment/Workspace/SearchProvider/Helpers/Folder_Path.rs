//! # LibraryMountain::Environment::Workspace::SearchProvider::Helpers::Folder_Path: resolve one `folders` entry (`file://` URI or absolute path) to a path

/// Resolve one `folders` entry (`file://` URI or absolute path) to a path.
pub(crate) fn Fn(Text: &str) -> Option<PathBuf> {
	match url::Url::parse(Text) {
		Ok(URL) => URL.to_file_path().ok(),

		Err(_) => {
			let Path = PathBuf::from(Text);

			match Path.is_absolute() {
				true => Some(Path),

				false => None,
			}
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
