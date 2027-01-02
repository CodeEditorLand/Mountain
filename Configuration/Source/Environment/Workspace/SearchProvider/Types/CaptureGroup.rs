//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::CaptureGroup: one matched regex capture group within the preview line

/// One matched regex capture group within the preview line.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TypesCaptureGroupRowType {
	/// 1-based capture group index (group 0 is the whole match and stays in
	/// `columns`).
	pub(crate) index: usize,

	/// 0-based UTF-16 code-unit offset where the group starts (code units
	/// of the serialized `preview`, same unit as `columns`).
	pub(crate) start: u64,

	/// 0-based UTF-16 code-unit offset where the group ends (code units
	/// of the serialized `preview`, same unit as `columns`).
	pub(crate) end: u64,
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
