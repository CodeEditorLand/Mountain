//! # Mountain::RPC::CocoonService::FileSystem::FindFiles
//!
//! ## What this is
//!
//! Walks every workspace root (cwd when none are open) collecting `file://` URIs
//! whose relative path matches the globset pattern, on a blocking thread with a
//! parallel ignore-walker; hidden files are walked and no ignore rule is
//! consulted.
//!
//! ## What it refuses
//!
//! - An invalid pattern: `Status::invalid_argument` `"find_files: invalid
//!   pattern …"`; walker errors: skipped.
use globset::Glob;
use tonic::{Response, Status};
use ::Vine::Generated::{FindFilesRequest, FindFilesResponse};

use crate::{RPC::CocoonService::CocoonServiceImpl, dev_log};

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
		.environment
		.ApplicationState
		.Workspace
		.WorkSpaceFolders
		.lock()
		.iter()
		.map(|F| std::path::PathBuf::from(F.URI.path()))
		.collect();

	let SearchRoots = if Roots.is_empty() {
		vec![M!(std::env::current_dir() |> Default)]
	} else {
		Roots
	};

	// Every root is its own parallel walk: the ignore walker fans entries out
	// across its own worker threads, and the matches are collected behind one
	// mutex only when a file matches. Hidden files are walked and no ignore
	// rule is consulted, matching the plain recursive walk this replaces.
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
								Guard.push(format!(
									"file://{}",

									Entry.path().display()
								))
							},

							Err(_) => {},
						}
					}

					ignore::WalkState::Continue
				})
			});
		}

		let Collected = match Matches.lock() {
			Ok(Guard) => Guard.clone(),

			Err(Cause) => Cause.into_inner().clone(),
		};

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
