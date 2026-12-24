//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Queries::FileSearchUrls: leaf

use std::{
	collections::{HashMap, HashSet},
	path::PathBuf,
	sync::{
		Arc,
		Mutex,
		OnceLock,
		atomic::{AtomicU64, Ordering as AtomicOrdering},
	},
	time::{Duration, Instant},
};
use bbtree::unsync::BBTreeMap;
use Common::{
	Configuration::{DTO::Overrides, Provider::Trait as _},
	DTO::Struct,
	Error::Common as Error_Common,
	LanguageFeature::{DTO::ProviderType, Registry::Trait as _},
	Storage::Provider::Trait as _,
	Workspace,
	Workspace::{EditApplier::Trait as _, Provider::Trait as _},
};
use async_trait::async_trait;
use globset::GlobBuilder;
use ignore::WalkBuilder;
use serde_json::{Value, json};
use tokio::sync::Notify;
use url::Url;
use super::super::super::super::super::MountainEnvironment::MountainEnvironment;
use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::Struct as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::UrlFromSearchResource::Fn as UrlFromSearchResource;
/// Flattens the streamed `$handleFileMatch` batches into deduplicated file
/// URIs.
pub(in crate::Environment::Workspace::WorkspaceProvider) fn Fn(Batches:&[Value]) -> Vec<Url> {
	let mut Seen = HashSet::new();

	let mut URLs = Vec::new();

	for Batch in Batches {
		let Items:Vec<&Value> = match Batch {
			Value::Array(Items) => Items.iter().collect(),

			Value::Null => Vec::new(),

			Other => vec![Other],
		};

		for Item in Items {
			if let Some(URL) = UrlFromSearchResource(Item) {
				if Seen.insert(URL.to_string()) {
					URLs.push(URL);
				}
			}
		}
	}

	URLs
}
