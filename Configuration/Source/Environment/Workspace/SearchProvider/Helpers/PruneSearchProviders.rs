//! # LibraryMountain::Environment::Workspace::SearchProvider::Helpers::PruneSearchProviders: removes the search-provider registrations owned by `Handle` (and any file/text row registered under a non-empty `Scheme`)

/// Removes the search-provider registrations owned by `Handle` (and any
/// file/text row registered under a non-empty `Scheme`) from the MainThread
/// search-provider registries.
///
/// The bare `$unregisterProvider(handle)` wire name is shared by the file
/// system and search shapes; the shared unregister atom calls this so a
/// disposed extension search provider is no longer invoked by
/// `Workspace::Provider::Trait::{InvokeFileSearchProvider,
/// InvokeTextSearchProvider}`. File/text registrations are keyed by scheme
/// with the handle stored in the entry; AI text-search registrations are
/// keyed by handle.
pub(crate) fn Fn(Environment: &MountainEnvironment, Handle: u64, Scheme: &str) {
	let Services = &Environment.ApplicationState.Feature.MainThread.Services;

	let Scheme = Scheme.trim();

	for Registry in
		[&Services.FileSearchProviders, &Services.TextSearchProviders]
	{
		for Key in Registry.Keys() {
			if Registry
				.Get(&Key)
				.and_then(|Entry| Entry.get("handle").and_then(Value::as_u64))
				.map(|EntryHandle| EntryHandle == Handle)
				.unwrap_or(false)
				|| (!Scheme.is_empty() && Key == Scheme)
			{
				crate::MainThreadWriteSync!(Registry, Remove(&Key));
			}
		}
	}

	crate::MainThreadWriteSync!(
		Services.AITextSearchProviders,
		Remove(&Handle.to_string())
	);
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
