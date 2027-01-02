//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Operations::WillURIStringOf: reads a URI string from an ext-host URI value (string, `{ external }`, `{ value }` or URI components)

/// Reads a URI string from an ext-host URI value (string, `{ external }`,
/// `{ value }` or URI components).
pub(crate) fn Fn(Value: &Value) -> Option<String> {
	match Value {
		Value::String(Text) if !Text.is_empty() => Some(Text.clone()),

		Value::Object(Object) => {
			if let Some(External) =
				Object.get("external").and_then(Value::as_str)
			{
				if !External.is_empty() {
					return Some(External.to_string());
				}
			}

			if let Some(Text) = Object.get("value").and_then(Value::as_str) {
				if !Text.is_empty() {
					return Some(Text.to_string());
				}
			}

			let Authority =
				Object.get("authority").and_then(Value::as_str).unwrap_or("");

			let Path = Object.get("path").and_then(Value::as_str).unwrap_or("");

			let Query =
				Object.get("query").and_then(Value::as_str).unwrap_or("");

			let Fragment =
				Object.get("fragment").and_then(Value::as_str).unwrap_or("");

			Some(Hosted::URL::Build_Reference::Fn(
				Object.get("scheme").and_then(Value::as_str)?,
				Authority,
				Path,
				Query,
				Fragment,
			))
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

use crate::Environment::MountainEnvironment::MountainEnvironment;

use crate::{
	ApplicationState::DTO::Workspace::WorkSpaceFolderStateDTO::WorkspaceWorkSpaceFolderStateDTORowType as WorkSpaceFolderStateDTO,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::ComputeLineOffsets,
	VSCode::editor::common::core::text::positionToOffsetImpl::PositionOffsetTransformer::getOffset::LinePosToOffset,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractGlobPattern,
	VSCode::workbench::api::common::extHostTypeConverters::GlobPattern::to::ExtractRelativeBase,
	dev_log,
};
