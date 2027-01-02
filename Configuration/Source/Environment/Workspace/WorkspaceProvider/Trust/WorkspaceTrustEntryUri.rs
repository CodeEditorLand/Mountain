//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::WorkspaceTrustEntryUri: the URI text of one `uriTrustInfo` entry: the stock renderer stores `UriComponents`

/// The URI text of one `uriTrustInfo` entry: the stock renderer stores
/// `UriComponents` `{ scheme, authority, path, query, fragment }` (from
/// `URI.toJSON()`), while older or hand-written lists may hold a plain URL
/// string. Builds `<scheme>://<authority><path>` for the component shape.
pub(crate) fn Fn(Entry: &Value) -> Option<String> {
	match Entry.get("uri")? {
		Value::String(URI) => Some(URI.clone()),

		Value::Object(Components) => {
			let Scheme = Components.get("scheme")?.as_str()?;

			let Authority = Components
				.get("authority")
				.and_then(Value::as_str)
				.unwrap_or("");

			let Path =
				Components.get("path").and_then(Value::as_str).unwrap_or("");

			Some(format!("{}://{}{}", Scheme, Authority, Path))
		},

		_ => None,
	}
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

use super::super::super::super::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};

use super::ReadWorkspaceTrustBridge::Fn as ReadWorkspaceTrustBridge;
