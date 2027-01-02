//! # LibraryMountain::Environment::Workspace::WorkspaceProvider::Documents::DecodeContentBytes: extracts raw bytes from a decoded content DTO (`Uint8Array` array, text or `{ value }` carrier)

/// Extracts raw bytes from a decoded content DTO (`Uint8Array` array, text or
/// `{ value }` carrier).
pub(crate) fn Fn(Content: &Value) -> Vec<u8> {
	match Content {
		Value::Array(Items) => {
			Items
				.iter()
				.filter_map(|Each| Each.as_u64().map(|Byte| Byte as u8))
				.collect()
		},

		Value::String(Text) => Text.clone().into_bytes(),

		Value::Object(Object) => {
			match Object.get("value") {
				Some(Value::Array(_)) => {
					DecodeContentBytes(
						Object.get("value").unwrap_or(&Value::Null),
					)
				},

				Some(Value::String(Text)) => {
					use base64::Engine as _;

					base64::engine::general_purpose::STANDARD
						.decode(Text)
						.unwrap_or_else(|_| Text.clone().into_bytes())
				},

				_ => Vec::new(),
			}
		},

		_ => Vec::new(),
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

use self::Fn as DecodeContentBytes;
