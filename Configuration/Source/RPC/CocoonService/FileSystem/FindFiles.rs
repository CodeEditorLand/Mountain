//! # LibraryMountain::RPC::CocoonService::FileSystem::FindFiles: glob workspace files
//!
//! ## Legacy
//!
//! - Unreachable typed gRPC handler: `CocoonService` in `Vine.proto` exposes
//!   only the four generic RPCs (`ProcessMountainRequest`,
//!   `SendMountainNotification`, `CancelOperation` and
//!   `OpenChannelFromMountain`) and `CocoonService.rs` implements only those,
//!   so no live path calls this module. Retained as legacy reference until
//!   removal; any `sky://` emit in it remains listed in `SkyChannels.ts`
//!   `EmittedFrom` because that provenance is a syntactic scan.
//!
//! ## Contract
//!
//! - `Fn(Service, Request) -> Result<Response<FindFilesResponse>, Status>`:
//!   walks every open workspace root (the current directory when none is
//!   open) on a blocking thread with a parallel ignore-walker and returns
//!   `file://` URIs whose path relative to its root matches the globset
//!   pattern.
//! - `MUST` compile the request `pattern` with `globset::Glob` and match
//!   relative paths against it.
//! - `MUST` walk hidden files, consult no ignore rules
//!   (`standard_filters(false).hidden(false)`) and not follow symlinks
//!   (`follow_links(false)`).
//! - Refuses an invalid pattern with `Status::invalid_argument("find_files:
//!   invalid pattern ...")` (mechanism: `Glob::new` error mapped with
//!   `map_err`).
//!
//! ## Limits
//!
//! - Does not report walker errors: unreadable entries and strip-prefix
//!   failures are skipped (`Take_Ok_Or` returns `WalkState::Continue`).
//! - Does not report a `spawn_blocking` join failure or a `current_dir`
//!   failure: `unwrap_or_default()` yields an empty result list or empty root.
//! - Does not deduplicate matches across overlapping roots; results are sorted
//!   so the reply is deterministic despite the parallel walk.
//! - Workspace folders with a non-`file` URI are skipped
//!   (`to_file_path().ok()`); extension file-system provider schemes are not
//!   searched.
use globset::Glob;
use tonic::{Response, Status};
use Vine::Generated::{FindFilesRequest, FindFilesResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

/// Finds files matching a glob pattern under every workspace root.
///
/// # Errors
///
/// Returns `Status::invalid_argument` when the pattern does not compile.
pub async fn Fn(
	Service:&CocoonServiceImpl,

	Request:FindFilesRequest,
) -> Result<Response<FindFilesResponse>, Status> {
	dev_log!(
		"cocoon",
		"[CocoonService] Finding files with pattern: {}",
		Request.pattern
	);

	let Matcher = Glob::new(&Request.pattern)
		.map_err(|Error| {
			Status::invalid_argument(format!(
				"find_files: invalid pattern '{}': {}",
				Request.pattern, Error
			))
		})?
		.compile_matcher();

	let Roots:Vec<std::path::PathBuf> = Service
		.Environment
		.ApplicationState
		.Workspace
		.GetWorkSpaceFolders()
		.iter()
		.filter_map(|F| F.URI.to_file_path().ok())
		.collect();

	let SearchRoots = if Roots.is_empty() {
		vec![M!(std::env::current_dir() |> Default)]
	} else {
		Roots
	};

	// Every root is its own parallel walk: the ignore walker fans entries out
	// across its own worker threads, and the matches are collected behind one
	// mutex only when a file matches. Hidden files are walked and no ignore
	// rule is consulted.
	let URIs = M!(tokio::task::spawn_blocking(move || {
		let Matches =
			std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));

		for Root in &SearchRoots {
			let mut Builder = ignore::WalkBuilder::new(Root);

			Builder.standard_filters(false).hidden(false).follow_links(false);

			let Walk = Builder.build_parallel();

			let Matches = std::sync::Arc::clone(&Matches);

			Walk.run(|| {
				let Matcher = Matcher.clone();

				let Root = Root.clone();

				let Matches = std::sync::Arc::clone(&Matches);

				Box::new(move |Result| {
					let Entry = M!(Take_Ok_Or(
						Result,

						Entry,

						_,

						return ignore::WalkState::Continue
					));

					match Entry.file_type().map(|Each| Each.is_file()) {
						Some(true) => {},

						_ => return ignore::WalkState::Continue,
					}

					let Relative = M!(Take_Ok_Or(
						Entry.path().strip_prefix(&Root),

						Each,

						_,

						return ignore::WalkState::Continue
					));

					if Matcher.is_match(Relative) {
						match Matches.lock() {
							Ok(mut Guard) => {
								Guard.push(
									crate::VSCode::base::common::uri::URI::file::URL(
										Entry.path(),
									),
								)
							},

							Err(_) => {},
						}
					}

					ignore::WalkState::Continue
				})
			});
		}

		let mut Collected = match Matches.lock() {
			Ok(Guard) => Guard.clone(),

			Err(Cause) => Cause.into_inner().clone(),
		};

		// The ignore walker is parallel, so push order is scheduling order;
		// sort the final list so callers see a deterministic reply.
		Collected.sort();

		Collected
	})
	.await
	|> Default);

	dev_log!(
		"cocoon",
		"[CocoonService] find_files: {} results for pattern '{}'",
		URIs.len(),
		Request.pattern
	);

	Ok(Response::new(FindFilesResponse { uris:URIs }))
}
