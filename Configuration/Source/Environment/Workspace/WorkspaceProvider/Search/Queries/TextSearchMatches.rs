//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Queries::TextSearchMatches: leaf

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
/// Flattens the streamed `$handleTextMatch` batches into the returned
/// `IFileMatch`-shaped array, normalising each `resource` to a URI string.
pub(in crate::Environment::Workspace::WorkspaceProvider) fn Fn(Batches:Vec<Value>) -> Value {
	let mut Matches = Vec::new();

	for Batch in Batches {
		match Batch {
			Value::Array(Items) => {
				for mut Item in Items {
					if let Some(Object) = Item.as_object_mut() {
						if let Some(Resource) = Object.get("resource").cloned()
						{
							if let Some(URL) = UrlFromSearchResource(&Resource)
							{
								Object.insert(
									"resource".to_string(),
									Value::String(URL.to_string()),
								);
							}
						}
					}

					Matches.push(Item);
				}
			},

			Value::Null => {},

			Other => Matches.push(Other),
		}
	}

	Value::Array(Matches)
}
