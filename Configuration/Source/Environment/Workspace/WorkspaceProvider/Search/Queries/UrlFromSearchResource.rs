//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Search::Queries::UrlFromSearchResource: leaf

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
/// Parses one URI-shaped search resource (bare string or `UriComponents`
/// object) into a `Url`.
pub(in crate::Environment::Workspace::WorkspaceProvider) fn Fn(Resource:&Value) -> Option<Url> {
	match Resource {
		Value::String(Text) => Url::parse(Text).ok(),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				return Url::parse(External).ok();
			}

			if let Some(Inner) = Object.get("value").and_then(Value::as_str) {
				return Url::parse(Inner).ok();
			}

			let Scheme =
				Object.get("scheme").and_then(Value::as_str).unwrap_or("file");

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let mut Text = format!("{}://{}{}", Scheme, Authority, Path);

			if let Some(Query) = Object
				.get("query")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
			{
				Text.push('?');

				Text.push_str(Query);
			}

			if let Some(Fragment) = Object
				.get("fragment")
				.and_then(Value::as_str)
				.filter(|Text| !Text.is_empty())
			{
				Text.push('#');

				Text.push_str(Fragment);
			}

			Url::parse(&Text).ok()
		},

		_ => None,
	}
}
