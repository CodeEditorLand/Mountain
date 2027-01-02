//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Trust::WorkspaceTrustUriComponents: builds the stock `UriComponents` JSON (`{ scheme, authority, path, query, fragment }`, the shape `URI.toJSON()` writes) from a URL string

/// Builds the stock `UriComponents` JSON (`{ scheme, authority, path, query,
/// fragment }`, the shape `URI.toJSON()` writes) from a URL string, for
/// `uriTrustInfo` entries `PublishWorkspaceTrustBridge` writes.
pub(crate) fn Fn(URI: &str) -> Option<Value> {
	let Parsed = url::Url::parse(URI).ok()?;

	let mut Components = serde_json::Map::new();

	Components.insert(
		"scheme".to_string(),
		Value::String(Parsed.scheme().to_string()),
	);

	Components.insert(
		"authority".to_string(),
		Value::String(match Parsed.host_str() {
			Some(Host) => {
				match Parsed.port() {
					Some(Port) => format!("{Host}:{Port}"),

					None => Host.to_string(),
				}
			},

			None => String::new(),
		}),
	);

	Components
		.insert("path".to_string(), Value::String(Parsed.path().to_string()));

	Components.insert(
		"query".to_string(),
		Value::String(Parsed.query().unwrap_or("").to_string()),
	);

	Components.insert(
		"fragment".to_string(),
		Value::String(Parsed.fragment().unwrap_or("").to_string()),
	);

	Some(Value::Object(Components))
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
