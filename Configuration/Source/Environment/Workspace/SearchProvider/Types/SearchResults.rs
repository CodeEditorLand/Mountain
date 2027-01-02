//! # LibraryMountain::Environment::Workspace::SearchProvider::Types::SearchResults: shared result set the per-file sinks merge

/// Shared result set the per-file sinks merge into.
///
/// Default (`not(ReactorSearch)`): `Files` keeps merge-completion order so the
/// progressive `sky://search/progress` batches only ever append; `Index` maps
/// each `resource` URI to its slot in `Files`, turning the per-file merge from
/// a linear scan over every file already found into one tree lookup. Slots
/// never move because `Files` only grows during a search.
///
/// `ReactorSearch`: the shared state is a bounded top-K selector
/// (`SearchTopK::HelpersSearchTopK<FileMatch>`) keyed by `resource`. It retains
/// only the lexicographically smallest `offset + max_results` distinct files,
/// merges duplicate resources by appending matches in completion order exactly
/// like the default path, and keeps a claimed flag per retained file as the
/// incremental progress cursor. `TakeProgress` claims unclaimed retained files
/// (cloning each once so serialization/emission happen outside the lock);
/// files evicted from the top-K before being claimed are dropped and never
/// emitted. A file claimed by an earlier tick can later be evicted by a
/// smaller `resource`: progress is therefore a bounded preview that may show
/// transient files absent from the final page, while the final flush only
/// claims files still retained. `FinishPage` returns the retained files in
/// ascending `resource` order and applies `skip(offset).take(max_results)`
/// exactly like the default full-collect path.
#[cfg(not(feature = "ReactorSearch"))]
#[derive(Default)]
pub(crate) struct TypesSearchResultsRow {
	/// Matched files in merge-completion order.
	pub(crate) Files: Vec<FileMatch>,

	/// `resource` URI to slot in `Files`.
	pub(crate) Index: BBTreeMap<String, usize>,
}

/// Bounded top-K result set and progress cursor (`ReactorSearch`).
#[cfg(feature = "ReactorSearch")]
pub(crate) struct TypesSearchResultsRow {
	/// Retained files ordered by `resource`, with their progress claim state.
	TopK: SearchTopK::HelpersSearchTopK<FileMatch>,
}

#[cfg(feature = "ReactorSearch")]
impl Default for TypesSearchResultsRow {
	fn default() -> Self { Self::WithCapacity(10_000) }
}

#[cfg(feature = "ReactorSearch")]
impl TypesSearchResultsRow {
	/// Create an empty result set retaining at most `Capacity` files.
	pub(crate) fn WithCapacity(Capacity: usize) -> Self {
		Self { TopK: SearchTopK::HelpersSearchTopK::WithCapacity(Capacity) }
	}

	/// Create an empty result set sized for `skip(Offset).take(MaxResults)`.
	pub(crate) fn ForPage(Offset: usize, MaxResults: usize) -> Self {
		Self::WithCapacity(SearchTopK::PageCapacity(Offset, MaxResults))
	}

	/// Merge one file's matches into the bounded result set.
	///
	/// Empty match lists are ignored (the sink already skips them). A
	/// duplicate `resource` appends in completion order to the retained entry
	/// when it is still in the top-K; a duplicate of an evicted resource can
	/// never re-enter the top-K and is dropped.
	pub(crate) fn Merge(&mut self, Resource: String, Own: Vec<TextMatch>) {
		if Own.is_empty() {
			return;
		}

		let NewFile = FileMatch { matches: Own, resource: Resource.clone() };

		self.TopK.Offer(Resource, NewFile, |Existing, NewFile| {
			Existing.matches.extend(NewFile.matches);
		});
	}

	/// Claim and return every retained file not yet emitted by progress, in
	/// ascending `resource` order.
	pub(crate) fn TakeProgress(&mut self) -> Vec<FileMatch> {
		self.TopK.TakeProgress()
	}

	/// Consume the retained files in ascending `resource` order and return
	/// the requested page.
	pub(crate) fn FinishPage(
		self,

		Offset: usize,

		MaxResults: usize,
	) -> Vec<FileMatch> {
		self.TopK.IntoValues().skip(Offset).take(MaxResults).collect()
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
use bbtree::unsync::BBTreeMap;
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

use super::{
	super::super::super::{MountainEnvironment::MountainEnvironment, Utility},
	FileMatch::TypesFileMatchRowType as FileMatch,
};
#[cfg(feature = "ReactorSearch")]
use super::{
	super::Helpers::SearchTopK,
	TextMatch::TypesTextMatchRowType as TextMatch,
};
use crate::dev_log;
