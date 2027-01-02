//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Queries::SearchFolderQueries: builds the `folderQueries` array the ext host's search managers expect from `SearchOptions` and optional per-folder encoding

/// Builds the `folderQueries` array the ext host's file/text search managers
/// expect from the shared `SearchOptions` and optional per-folder encoding.
pub(crate) fn Fn(
	Environment: &MountainEnvironment,

	Options:&Common::Workspace::DTO::Search::SearchOptions::SearchSearchOptions,

	Encoding: Option<&str>,
) -> Vec<Value> {
	let Folders: Vec<Url> = match Options.Folder.trim() {
		"" => {
			Environment
				.ApplicationState
				.Workspace
				.GetWorkSpaceFolders()
				.into_iter()
				.map(|Folder| Folder.URI)
				.collect()
		},

		Text => {
			match Url::parse(Text) {
				Ok(Folder) => vec![Folder],

				Err(_) => Vec::new(),
			}
		},
	};

	let Includes = SearchGlobMap(&Options.Includes);

	let Excludes = SearchGlobMap(&Options.Excludes);

	Folders
		.into_iter()
		.map(|Folder| {
			let mut Query = json!({
				"disregardGlobalIgnoreFiles": !Options.UseGlobalIgnoreFiles,
				"disregardIgnoreFiles": !Options.UseIgnoreFiles,
				"disregardParentIgnoreFiles": !Options.UseParentIgnoreFiles,
				"folder": SearchFolderComponents(&Folder),
				"ignoreSymlinks": !Options.FollowSymlinks,
			});

			if let Some(Object) = Query.as_object_mut() {
				if !Includes
					.as_object()
					.map(|Map| Map.is_empty())
					.unwrap_or(true)
				{
					Object
						.insert("includePattern".to_string(), Includes.clone());
				}

				if !Excludes
					.as_object()
					.map(|Map| Map.is_empty())
					.unwrap_or(true)
				{
					Object.insert(
						"excludePattern".to_string(),
						json!([{ "pattern": Excludes }]),
					);
				}

				if let Some(Encoding) = Encoding.filter(|Text| !Text.is_empty())
				{
					Object.insert("fileEncoding".to_string(), json!(Encoding));
				}
			}

			Query
		})
		.collect()
}

use std::{path::PathBuf, sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	}, time::{Duration, Instant}};


use Common::{
	Configuration::{DTO::Overrides, Provider::ConfigurationProvider as _},
	DTO::RuntimeDTO,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::ContractRegistryTrait as _},
	Storage::Provider::StorageProviderTrait as _,
	Workspace,
	Workspace::{EditApplier::WorkspaceEditApplier as _, Provider::WorkspaceProviderTrait as _},
};

use async_trait::async_trait;

use globset::GlobBuilder;

use ignore::WalkBuilder;

use serde_json::{Value, json};

use tokio::sync::Notify;

use url::Url;

use super::super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::SearchFolderComponents::Fn as SearchFolderComponents;

use super::SearchGlobMap::Fn as SearchGlobMap;
