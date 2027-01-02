//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Queries::FileSearchURLs: flattens the streamed `$handleFileMatch` batches into deduplicated file URIs

/// Flattens the streamed `$handleFileMatch` batches into deduplicated file
/// URIs.
pub(crate) fn Fn(Batches: &[Value]) -> Vec<Url> {
	let mut Seen = BBTreeSet::new();

	let mut URLs = Vec::new();

	for Batch in Batches {
		let Items: Vec<&Value> = match Batch {
			Value::Array(Items) => Items.iter().collect(),

			Value::Null => Vec::new(),

			Other => vec![Other],
		};

		for Item in Items {
			if let Some(URL) = URLFromSearchResource(Item) {
				if Seen.insert(URL.to_string()) {
					URLs.push(URL);
				}
			}
		}
	}

	URLs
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

use super::URLFromSearchResource::Fn as URLFromSearchResource;

use bbtree::unsync::BBTreeSet;
